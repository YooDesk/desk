// Test-only, fixed-peer UDP forwarder. ICE/DTLS/SCTP bytes remain opaque.
import dgram from 'node:dgram';
import {networkInterfaces} from 'node:os';
import {once} from 'node:events';
import assert from 'node:assert/strict';

export async function createIceProxy() {
  const addresses=Object.values(networkInterfaces()).flat().filter(x=>x.family==='IPv4'&&!x.internal).map(x=>x.address);
  assert(addresses.length,'an active IPv4 interface is required');
  const host=addresses[0],a=dgram.createSocket('udp4'),b=dgram.createSocket('udp4');
  for(const socket of [a,b]){socket.bind(0,host);await once(socket,'listening');}
  let browser,native,drop=false,lossPercent=0,seed=1;
  const stats={received:0,forwarded:0,dropped:0,rejected:0,bytes:0};
  function forward(socket,peer,expected,data,info){
    stats.received++;
    if(!peer||!expected||info.address!==expected.address||info.port!==expected.port){stats.rejected++;return;}
    seed^=seed<<13;seed^=seed>>>17;seed^=seed<<5;
    if(drop||(seed>>>0)/4294967296*100<lossPercent){stats.dropped++;return;}
    stats.forwarded++;stats.bytes+=data.length;
    socket.send(data,peer.port,peer.address);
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
  return {host,stats,sdp,rewrite,setDrop(value){drop=value;},
    setLoss(percent,initialSeed=1){
      assert(Number.isFinite(percent)&&percent>=0&&percent<=100);
      assert(Number.isInteger(initialSeed)&&initialSeed>0&&initialSeed<=0xffffffff);
      lossPercent=percent;seed=initialSeed;
    },
    endpoints(){return {browser,native,a:a.address(),b:b.address()};},
    async close(){await Promise.all([a,b].map(socket=>new Promise(resolve=>socket.close(resolve))));}};
}
