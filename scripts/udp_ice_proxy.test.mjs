import test from 'node:test';
import assert from 'node:assert/strict';
import dgram from 'node:dgram';
import {once} from 'node:events';
import {createIceProxy} from './udp_ice_proxy.mjs';
import {setTimeout as delay} from 'node:timers/promises';

test('transparent TURN fixture pins the client and forwards unchanged packets in both directions',{timeout:5000},async()=>{
  const server=dgram.createSocket('udp4'),client=dgram.createSocket('udp4');
  let proxy;
  try{
    server.bind(0,'0.0.0.0');await once(server,'listening');
    proxy=await createIceProxy({turnTargetPort:server.address().port});
    client.bind(0,proxy.host);await once(client,'listening');
    const request=Buffer.alloc(20);request.writeUInt16BE(3);request.writeUInt32BE(0x2112a442,4);
    const received=once(server,'message');
    client.send(request,proxy.endpoints().b.port,proxy.host);
    const [wire,peer]=await received;assert.deepEqual(wire,request);
    const response=Buffer.from('opaque TURN response'),reply=once(client,'message');
    server.send(response,peer.port,peer.address);assert.deepEqual((await reply)[0],response);
    proxy.setLoss(100,7823);client.send(request,proxy.endpoints().b.port,proxy.host);
    for(let i=0;i<100&&proxy.stats.dropped<1;i++)await delay(10);
    assert.equal(proxy.stats.directions.toNative.randomDropped,1);
  }finally{client.close();server.close();await proxy?.close();}
});

test('enabled recovery trace distinguishes actual random drops and completed forwarding',{timeout:5000},async()=>{
  const proxy=await createIceProxy({recoveryDiagnostics:true}),sockets=[];
  try{
    for(let i=0;i<2;i++){
      const socket=dgram.createSocket('udp4');sockets.push(socket);
      socket.bind(0,proxy.host);await once(socket,'listening');
    }
    const [browser,native]=sockets;
    const candidate=port=>`candidate:1 1 udp 2130706431 ${proxy.host} ${port} typ host`;
    proxy.rewrite(candidate(browser.address().port),'browser');
    proxy.rewrite(candidate(native.address().port),'native');
    const endpoints=proxy.endpoints(),payload=Buffer.alloc(1225,0x52);
    proxy.setLoss(100,7823);
    native.send(payload,endpoints.a.port,proxy.host);
    for(let i=0;i<100&&proxy.stats.directions.toBrowser.randomDropped<1;i++)await delay(10);
    assert.equal(proxy.stats.directions.toBrowser.randomDropped,1);
    proxy.setLoss(0,7823);
    const received=once(browser,'message');
    native.send(payload,endpoints.a.port,proxy.host);
    assert.deepEqual((await received)[0],payload);
    const reverse=once(native,'message');
    browser.send(Buffer.from('private-probe'),endpoints.b.port,proxy.host);
    assert.equal((await reverse)[0].toString(),'private-probe');
    const total=(trace,direction,outcome)=>trace.rows.reduce((n,row)=>n+(row.directions[direction]?.counts[outcome]||0),0);
    for(let i=0;i<100&&total(proxy.stats.recoveryTrace,'toNative','sendOk')<1;i++)await delay(10);
    const trace=proxy.stats.recoveryTrace;
    assert.equal(total(trace,'toBrowser','received'),2);
    assert.equal(total(trace,'toBrowser','randomDropped'),1);
    assert.equal(total(trace,'toBrowser','sendCalled'),1);assert.equal(total(trace,'toBrowser','sendOk'),1);
    assert.equal(total(trace,'toNative','sendOk'),1);
    const sizes=trace.rows.flatMap(row=>row.directions.toBrowser?.sizes||[]);
    assert.equal(sizes.filter(row=>row.bytes===1225).reduce((n,row)=>n+row.randomDropped,0),1);
    assert.equal(proxy.stats.directions.toBrowser.forwarded,1);
    assert(!JSON.stringify(trace).includes(proxy.host));assert(!JSON.stringify(trace).includes('private-probe'));
  }finally{
    await Promise.all(sockets.map(socket=>new Promise(resolve=>socket.close(resolve))));
    await proxy.close();
  }
});

test('UDP fixture rejects alternative ICE endpoints and unbound packet sources',{timeout:5000},async()=>{
  const proxy=await createIceProxy(),sockets=[];
  try{
    for(let i=0;i<3;i++){
      const socket=dgram.createSocket('udp4');sockets.push(socket);
      socket.bind(0,proxy.host);await once(socket,'listening');
    }
    const [browser,native,stranger]=sockets;
    const candidate=port=>`candidate:1 1 udp 2130706431 ${proxy.host} ${port} typ host`;
    assert(proxy.rewrite(candidate(browser.address().port),'browser'));
    assert(proxy.rewrite(candidate(native.address().port),'native'));
    assert.equal(proxy.rewrite(candidate(stranger.address().port),'browser'),null);
    assert.equal(proxy.rewrite(candidate(stranger.address().port),'native'),null);
    assert.equal(proxy.rewrite(candidate(browser.address().port).replace(' udp ',' tcp '),'browser'),null);
    let delivered=0;browser.on('message',()=>delivered++);
    const endpoints=proxy.endpoints();
    stranger.send(Buffer.from('unbound'),endpoints.a.port,proxy.host);
    for(let i=0;i<100&&proxy.stats.rejected===0;i++)await delay(10);
    assert.equal(proxy.stats.rejected,1);
    // Await a valid packet after the invalid source, proving the forwarder is live.
    const received=once(browser,'message');
    native.send(Buffer.from('bound'),endpoints.a.port,proxy.host);
    const [data,info]=await received;
    assert.equal(data.toString(),'bound');assert.equal(info.port,endpoints.b.port);
    assert.equal(delivered,1);assert.equal(proxy.stats.rejected,1);
  }finally{
    await Promise.all(sockets.map(socket=>new Promise(resolve=>socket.close(resolve))));
    await proxy.close();
  }
});

test('queue pressure and forced discard are attributed to their actual direction',{timeout:5000},async()=>{
  const proxy=await createIceProxy(),sockets=[];
  try{
    for(let i=0;i<2;i++){
      const socket=dgram.createSocket('udp4');sockets.push(socket);
      socket.bind(0,proxy.host);await once(socket,'listening');
    }
    const [browser,native]=sockets;
    const candidate=port=>`candidate:1 1 udp 2130706431 ${proxy.host} ${port} typ host`;
    proxy.rewrite(candidate(browser.address().port),'browser');
    proxy.rewrite(candidate(native.address().port),'native');
    proxy.setRate(8,16*1024);
    const endpoints=proxy.endpoints();
    for(let i=0;i<32;i++)native.send(Buffer.alloc(1200),endpoints.a.port,proxy.host);
    const received=once(native,'message');
    browser.send(Buffer.from('independent'),endpoints.b.port,proxy.host);
    await received;
    for(let i=0;i<100&&proxy.stats.directions.toBrowser.received<32;i++)await delay(10);
    const down=proxy.stats.directions.toBrowser,up=proxy.stats.directions.toNative;
    assert.equal(down.received,32);assert(down.queueDropped>0);
    assert(down.peakQueuedBytes<=16*1024);assert(down.queuedBytes>0);
    assert.equal(up.received,1);assert.equal(up.forwarded,1);assert.equal(up.queueDropped,0);
    assert.equal(down.queueDropped,proxy.stats.queueDropped);
    proxy.setDrop(true);
    assert(down.forcedDropped>0);assert.equal(down.queuedBytes,0);assert.equal(up.forcedDropped,0);
    assert.equal(down.dropped,down.queueDropped+down.forcedDropped);
    assert.equal(proxy.stats.queuedBytes,0);
  }finally{
    await Promise.all(sockets.map(socket=>new Promise(resolve=>socket.close(resolve))));
    await proxy.close();
  }
});
