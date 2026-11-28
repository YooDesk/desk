// Test-only, fixed-peer UDP forwarder. ICE/DTLS/SCTP bytes remain opaque.
import dgram from 'node:dgram';
import {networkInterfaces} from 'node:os';
import {once} from 'node:events';
import assert from 'node:assert/strict';
import {enableUdpClock} from './udp_clock.mjs';

export async function createIceProxy() {
  const clock=enableUdpClock();
  const addresses=Object.values(networkInterfaces()).flat().filter(x=>x.family==='IPv4'&&!x.internal).map(x=>x.address);
  assert(addresses.length,'an active IPv4 interface is required');
  const host=addresses[0],a=dgram.createSocket('udp4'),b=dgram.createSocket('udp4');
  for(const socket of [a,b]){
    socket.bind(0,host);await once(socket,'listening');
    // Windows defaults to 64 KiB: a timer-batched 40 Mbps burst can overflow
    // before Node emits a 'message', invisible to the explicit loss counters.
    socket.setRecvBufferSize(1024*1024);socket.setSendBufferSize(1024*1024);
  }
  let browser,native,drop=false,lossPercent=0,seed=1,delayMs=0,rateBps=0,queueLimit=512*1024;
  const queues=new Map([a,b].map(socket=>[socket,{items:[],bytes:0,timer:null,nextAt:0}]));
  const stats={received:0,forwarded:0,dropped:0,rejected:0,bytes:0,queueDropped:0,queuedBytes:0,peakQueuedBytes:0,
    toBrowserBytes:0,toNativeBytes:0,
    deliveryLateMaxMs:0,deliveryLateOver10Ms:0,deliveryLateOver50Ms:0};
  function deliver(socket,peer,data){
    stats.forwarded++;stats.bytes+=data.length;
    if(socket===b)stats.toBrowserBytes+=data.length;else stats.toNativeBytes+=data.length;
    socket.send(data,peer.port,peer.address);
  }
  function flush(socket){
    const queue=queues.get(socket);queue.timer=null;
    // A late timer must not release the entire backlog as one artificial UDP
    // burst into a browser's small socket buffer. Yield after at most 19 KiB.
    let batch=0;
    while(queue.items.length&&Math.max(queue.items[0].due,queue.nextAt)<=performance.now()&&batch++<16){
      const item=queue.items.shift();queue.bytes-=item.data.length;stats.queuedBytes-=item.data.length;
      const late=Math.max(0,performance.now()-Math.max(item.due,queue.nextAt));
      stats.deliveryLateMaxMs=Math.max(stats.deliveryLateMaxMs,late);
      if(late>10)stats.deliveryLateOver10Ms++;
      if(late>50)stats.deliveryLateOver50Ms++;
      deliver(socket,item.peer,item.data);
      if(rateBps)queue.nextAt+=item.data.length*8000/rateBps;
    }
    if(queue.items.length)queue.timer=setTimeout(()=>flush(socket),Math.max(1,Math.max(queue.items[0].due,queue.nextAt)-performance.now()));
  }
  function forward(socket,peer,expected,data,info){
    stats.received++;
    if(!peer||!expected||info.address!==expected.address||info.port!==expected.port){stats.rejected++;return;}
    seed^=seed<<13;seed^=seed>>>17;seed^=seed<<5;
    if(drop||(seed>>>0)/4294967296*100<lossPercent){stats.dropped++;return;}
    const queue=queues.get(socket);
    if(!delayMs&&!rateBps&&!queue.items.length){deliver(socket,peer,data);return;}
    if(queue.bytes+data.length>queueLimit){stats.dropped++;stats.queueDropped++;return;}
    // One timer per direction; absolute deadlines avoid Windows timer drift.
    const due=Math.max(performance.now()+delayMs,queue.items.at(-1)?.due??0);
    if(!queue.items.length)queue.nextAt=Math.max(queue.nextAt,due);
    queue.items.push({data,peer,due});queue.bytes+=data.length;stats.queuedBytes+=data.length;
    stats.peakQueuedBytes=Math.max(stats.peakQueuedBytes,stats.queuedBytes);
    if(!queue.timer)queue.timer=setTimeout(()=>flush(socket),Math.max(1,due-performance.now()));
  }
  a.on('message',(data,info)=>forward(b,browser,native,data,info));
  b.on('message',(data,info)=>forward(a,native,browser,data,info));
  function rewrite(candidate,side){
    const parts=candidate.trim().replace(/^a:/,'').split(/\s+/);
    if(parts[2]?.toLowerCase()!=='udp'||parts[4]!==host||parts[7]!=='host')return null;
    const endpoint={address:parts[4],port:Number(parts[5])};
    const current=side==='browser'?browser:native;
    if(current&&current.port!==endpoint.port)return null;
    if(side==='browser')browser=endpoint;else native=endpoint;
    parts[4]=host;parts[5]=String((side==='browser'?a:b).address().port);
    return parts.join(' ');
  }
  function sdp(value,side){
    return value.split('\r\n').flatMap(line=>{
      if(!line.startsWith('a=candidate:'))return [line];
      const result=rewrite(line,side);return result?['a='+result]:[];
    }).join('\r\n');
  }
  return {host,stats,sdp,rewrite,setDrop(value){
      drop=value;
      if(value)for(const queue of queues.values()){
        stats.dropped+=queue.items.length;stats.queuedBytes-=queue.bytes;
        clearTimeout(queue.timer);queue.timer=null;queue.items=[];queue.bytes=0;queue.nextAt=performance.now();
      }
    },
    setRate(bitsPerSecond,queueBytes=128*1024){
      assert(Number.isSafeInteger(bitsPerSecond)&&bitsPerSecond>=0&&bitsPerSecond<=200_000_000);
      assert(Number.isSafeInteger(queueBytes)&&queueBytes>=16*1024&&queueBytes<=512*1024);
      rateBps=bitsPerSecond;
      queueLimit=rateBps?queueBytes:512*1024;
      for(const [socket,queue] of queues){
        while(queue.bytes>queueLimit){
          const item=queue.items.pop();queue.bytes-=item.data.length;stats.queuedBytes-=item.data.length;
          stats.dropped++;stats.queueDropped++;
        }
        clearTimeout(queue.timer);queue.timer=null;queue.nextAt=Math.max(performance.now(),queue.items[0]?.due??0);
        if(queue.items.length)queue.timer=setTimeout(()=>flush(socket),1);
      }
    },
    setDelay(milliseconds){assert(Number.isFinite(milliseconds)&&milliseconds>=0&&milliseconds<=500);delayMs=milliseconds;},
    setLoss(percent,initialSeed=1){
      assert(Number.isFinite(percent)&&percent>=0&&percent<=100);
      assert(Number.isInteger(initialSeed)&&initialSeed>0&&initialSeed<=0xffffffff);
      lossPercent=percent;seed=initialSeed;
    },
    endpoints(){return {browser,native,a:a.address(),b:b.address(),clock,
      profile:{delayMs,rateBps,queueBytes:queueLimit,lossPercent},
      buffers:{receiveBytes:a.getRecvBufferSize(),sendBytes:a.getSendBufferSize()}};},
    async close(){
      for(const queue of queues.values()){clearTimeout(queue.timer);queue.items=[];queue.bytes=0;}
      stats.queuedBytes=0;
      await Promise.all([a,b].map(socket=>new Promise(resolve=>socket.close(resolve))));
    }};
}
