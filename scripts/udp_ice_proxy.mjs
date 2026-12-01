// Test-only, fixed-peer UDP forwarder. ICE/DTLS/SCTP bytes remain opaque.
import dgram from 'node:dgram';
import {networkInterfaces} from 'node:os';
import {once} from 'node:events';
import assert from 'node:assert/strict';
import {enableUdpClock} from './udp_clock.mjs';
import {createUdpRecoveryTrace} from './udp_recovery_trace.mjs';

export async function createIceProxy({recoveryDiagnostics=process.env.YOODESK_SCTP_RECOVERY_DIAGNOSTICS!==undefined,
  turnTargetPort,pacingGroup}={}) {
  assert(turnTargetPort===undefined||Number.isInteger(turnTargetPort)&&turnTargetPort>0&&turnTargetPort<=65535,
    'invalid fixture TURN target port');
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
  let browser,native=turnTargetPort?{address:host,port:turnTargetPort}:undefined,
    drop=false,lossPercent=0,seed=1,delayMs=0,rateBps=0,queueLimit=512*1024;
  const queues=new Map([a,b].map(socket=>[socket,{items:[],bytes:0,timer:null,nextAt:0}]));
  const pacingKey=socket=>socket===b?'toBrowser':'toNative';
  const deadline=(socket,queue)=>Math.max(queue.items[0].due,queue.nextAt);
  const stats={received:0,forwarded:0,dropped:0,rejected:0,bytes:0,queueDropped:0,queuedBytes:0,peakQueuedBytes:0,
    candidateChecks:{accepted:0,typeRejected:0,addressRejected:0,transportRejected:0,portRejected:0},
    toBrowserBytes:0,toNativeBytes:0,
    directions:Object.fromEntries(['toBrowser','toNative'].map(name=>[name,{received:0,forwarded:0,
      dropped:0,rejected:0,queueDropped:0,randomDropped:0,forcedDropped:0,queuedBytes:0,peakQueuedBytes:0,
      queueWaitSamples:0,queueWaitSumMs:0,queueWaitMaxMs:0}])),
    deliveryLateMaxMs:0,deliveryLateOver10Ms:0,deliveryLateOver50Ms:0};
  const direction=socket=>stats.directions[socket===b?'toBrowser':'toNative'];
  const recovery=createUdpRecoveryTrace({enabled:recoveryDiagnostics});
  const record=(socket,outcome,bytes)=>recovery.record(socket===b?'toBrowser':'toNative',outcome,bytes);
  Object.defineProperty(stats,'recoveryTrace',{enumerable:true,get:()=>recovery.snapshot()});
  function deliver(socket,peer,data){
    stats.forwarded++;stats.bytes+=data.length;
    direction(socket).forwarded++;
    if(socket===b)stats.toBrowserBytes+=data.length;else stats.toNativeBytes+=data.length;
    const bytes=data.length;
    record(socket,'sendCalled',bytes);
    try{
      socket.send(data,peer.port,peer.address,error=>{
        record(socket,error?'sendError':'sendOk',bytes);
        // Preserve the original no-callback dgram error event behavior.
        if(error)socket.emit('error',error);
      });
    }catch(error){record(socket,'sendThrow',bytes);throw error;}
  }
  function flush(socket){
    const queue=queues.get(socket);queue.timer=null;
    // A late timer must not release the entire backlog as one artificial UDP
    // burst into a browser's small socket buffer. Yield after at most 19 KiB.
    let batch=0;
    while(queue.items.length&&deadline(socket,queue)<=performance.now()&&batch++<16){
      const sendAt=deadline(socket,queue);
      const item=queue.items.shift();queue.bytes-=item.data.length;stats.queuedBytes-=item.data.length;
      const d=direction(socket),wait=performance.now()-item.queuedAt;
      d.queuedBytes=queue.bytes;d.queueWaitSamples++;d.queueWaitSumMs+=wait;
      d.queueWaitMaxMs=Math.max(d.queueWaitMaxMs,wait);
      const late=Math.max(0,performance.now()-Math.max(item.due,queue.nextAt));
      stats.deliveryLateMaxMs=Math.max(stats.deliveryLateMaxMs,late);
      if(late>10)stats.deliveryLateOver10Ms++;
      if(late>50)stats.deliveryLateOver50Ms++;
      deliver(socket,item.peer,item.data);
      if(rateBps){
        queue.nextAt=sendAt+item.data.length*8000/rateBps;
      }
    }
    if(queue.items.length)queue.timer=setTimeout(()=>flush(socket),Math.max(1,deadline(socket,queue)-performance.now()));
  }
  function forward(socket,peer,expected,data,info){
    stats.received++;
    const d=direction(socket);d.received++;
    record(socket,'received',data.length);
    if(!peer||!expected||info.address!==expected.address||info.port!==expected.port){stats.rejected++;d.rejected++;record(socket,'rejected',data.length);return;}
    seed^=seed<<13;seed^=seed>>>17;seed^=seed<<5;
    if(drop||(seed>>>0)/4294967296*100<lossPercent){
      stats.dropped++;d.dropped++;if(drop)d.forcedDropped++;else d.randomDropped++;
      record(socket,drop?'forcedDropped':'randomDropped',data.length);return;
    }
    const queue=queues.get(socket);
    if(!delayMs&&!rateBps&&!queue.items.length){deliver(socket,peer,data);return;}
    if(queue.bytes+data.length>queueLimit){stats.dropped++;stats.queueDropped++;d.dropped++;d.queueDropped++;record(socket,'queueDropped',data.length);return;}
    // One timer per direction; absolute deadlines avoid Windows timer drift.
    const queuedAt=performance.now();
    let due=Math.max(queuedAt+delayMs,queue.items.at(-1)?.due??0);
    // Reserve FIFO wire slots on arrival. Competing timer callbacks must not
    // repeatedly win the shared clock and starve another role's packets.
    if(rateBps&&pacingGroup){
      const key=pacingKey(socket);
      due=Math.max(due,pacingGroup[key]);
      pacingGroup[key]=due+data.length*8000/rateBps;
    }
    if(!queue.items.length)queue.nextAt=Math.max(queue.nextAt,due);
    queue.items.push({data,peer,due,queuedAt});queue.bytes+=data.length;stats.queuedBytes+=data.length;
    d.queuedBytes=queue.bytes;d.peakQueuedBytes=Math.max(d.peakQueuedBytes,queue.bytes);
    stats.peakQueuedBytes=Math.max(stats.peakQueuedBytes,stats.queuedBytes);
    if(!queue.timer)queue.timer=setTimeout(()=>flush(socket),Math.max(1,due-performance.now()));
  }
  a.on('message',(data,info)=>forward(b,browser,native,data,info));
  b.on('message',(data,info)=>{
    // Transparent TURN client fixture: pin the first local STUN requester.
    // Allocation, authentication, candidate addresses and packet bytes stay intact.
    if(turnTargetPort&&!browser&&info.address===host&&data.length>=20&&
      (data[0]&0xc0)===0&&data.readUInt32BE(4)===0x2112a442)
      browser={address:info.address,port:info.port};
    forward(a,native,browser,data,info);
  });
  function rewrite(candidate,side){
    const parts=candidate.trim().replace(/^a:/,'').split(/\s+/);
    if(parts[2]?.toLowerCase()!=='udp'){stats.candidateChecks.transportRejected++;return null;}
    if(parts[7]!=='host'){stats.candidateChecks.typeRejected++;return null;}
    if(parts[4]!==host){stats.candidateChecks.addressRejected++;return null;}
    const endpoint={address:parts[4],port:Number(parts[5])};
    const current=side==='browser'?browser:native;
    if(current&&current.port!==endpoint.port){stats.candidateChecks.portRejected++;return null;}
    stats.candidateChecks.accepted++;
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
      if(value)for(const [socket,queue] of queues){
        for(const item of queue.items)record(socket,'forcedDropped',item.data.length);
        const d=direction(socket);d.dropped+=queue.items.length;d.forcedDropped+=queue.items.length;d.queuedBytes=0;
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
          record(socket,'queueDropped',item.data.length);
          stats.dropped++;stats.queueDropped++;
          direction(socket).dropped++;direction(socket).queueDropped++;
        }
        direction(socket).queuedBytes=queue.bytes;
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
      for(const [socket,queue] of queues){clearTimeout(queue.timer);queue.items=[];queue.bytes=0;direction(socket).queuedBytes=0;}
      stats.queuedBytes=0;
      await Promise.all([a,b].map(socket=>new Promise(resolve=>socket.close(resolve))));
    }};
}
