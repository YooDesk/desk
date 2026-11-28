// Saturated UDP calibration is separate from SCTP's ability to hide packet loss.
import dgram from 'node:dgram';
import {once} from 'node:events';
import {setTimeout as delay} from 'node:timers/promises';
import {writeFile} from 'node:fs/promises';
import assert from 'node:assert/strict';
import {createIceProxy} from './udp_ice_proxy.mjs';

if(!process.argv[2])throw new Error('JSON output path required');
const report={v:1,passed:false,scope:'fixed-peer UDP forwarding capacity and delay; no product authorization or desktop',cases:[]};
try{
  for(const {delayMs,lossPercent,rateBps=0} of [{delayMs:0,lossPercent:0},{delayMs:50,lossPercent:0},
    {delayMs:0,lossPercent:5},{delayMs:50,lossPercent:5},
    {delayMs:0,lossPercent:0,rateBps:5_000_000},{delayMs:50,lossPercent:0,rateBps:5_000_000}]){
    const proxy=await createIceProxy(),sockets=[];
    try{
      proxy.setDelay(delayMs);proxy.setLoss(lossPercent,1);proxy.setRate(rateBps);
      for(let i=0;i<2;i++){
        const s=dgram.createSocket('udp4');s.bind(0,proxy.host);await once(s,'listening');
        s.setRecvBufferSize(64*1024);s.setSendBufferSize(1024*1024);sockets.push(s);
      }
      const [browser,native]=sockets;
      const candidate=port=>`candidate:1 1 udp 2130706431 ${proxy.host} ${port} typ host`;
      proxy.rewrite(candidate(browser.address().port),'browser');proxy.rewrite(candidate(native.address().port),'native');
      const count=8333,size=1200,bps=40_000_000,seen=new Set(),latencies=[];
      let corrupt=0,firstReceived=null,lastReceived=null;const sentAt=[];
      browser.on('message',data=>{
        const id=data.readUInt32BE(0);
        if(id>=count||data.length!==size||!data.subarray(4).every(x=>x===id%251))corrupt++;
        else {const now=performance.now();firstReceived??=now;lastReceived=now;seen.add(id);latencies.push(now-sentAt[id]);}
      });
      const started=performance.now(),endpoint=proxy.endpoints().a;
      for(let id=0;id<count;){
        const now=performance.now(),due=Math.min(count,Math.floor((now-started)*bps/8000/size)+1);
        for(let burst=0;id<due&&burst<64;id++,burst++){
          const data=Buffer.alloc(size,id%251);data.writeUInt32BE(id,0);sentAt[id]=performance.now();
          native.send(data,endpoint.port,proxy.host);
        }
        if(id<count)await delay(Math.max(1,started+id*size*8000/bps-performance.now()));
      }
      const sendMs=performance.now()-started;
      for(let n=0;n<100&&seen.size<count-proxy.stats.dropped;n++)await delay(10);
      latencies.sort((a,b)=>a-b);
      const result={delayMs,lossPercent,rateBps,count,received:seen.size,corrupt,receiverBufferBytes:browser.getRecvBufferSize(),actualMbps:count*size*8/sendMs/1000,
        forwardedMbps:(seen.size-1)*size*8/(lastReceived-firstReceived)/1000,
        p50Ms:latencies[Math.floor(latencies.length*.5)],p95Ms:latencies[Math.floor(latencies.length*.95)],
        clock:proxy.endpoints().clock,profile:proxy.endpoints().profile,proxy:{...proxy.stats}};
      report.cases.push(result);
      assert.equal(corrupt,0);
      assert.equal(proxy.stats.received,count,'UDP fixture lost packets before its receive callback');
      assert.equal(seen.size,count-proxy.stats.dropped,'UDP delivery does not match explicit loss counters');
      if(lossPercent)assert(Math.abs(proxy.stats.dropped/count*100-lossPercent)<1,'random loss rate failed calibration');
      assert(result.actualMbps>=38&&result.actualMbps<=42,'UDP sender was not calibrated to 40 Mbps');
      if(rateBps){
        assert(proxy.stats.queueDropped>0,'saturated capped queue did not exercise tail drop');
        assert(result.forwardedMbps>=4.75&&result.forwardedMbps<=5.25,'5 Mbps forwarding capacity was not calibrated');
      }else assert.equal(proxy.stats.queueDropped,0);
      assert(result.p50Ms>=delayMs,'configured delay was bypassed');
      assert(result.p95Ms<=delayMs+(rateBps?result.profile.queueBytes*8000/rateBps+100:50),'UDP fixture added excessive delay');
    }finally{
      await Promise.all(sockets.map(s=>new Promise(resolve=>s.close(resolve))));await proxy.close();
    }
  }
  report.passed=true;
}catch(error){report.error=error.message;process.exitCode=1;}
await writeFile(process.argv[2],JSON.stringify(report,null,2));console.log(JSON.stringify(report));
