import test from 'node:test';
import assert from 'node:assert/strict';
import dgram from 'node:dgram';
import {once} from 'node:events';
import {createIceProxy} from './udp_ice_proxy.mjs';
import {setTimeout as delay} from 'node:timers/promises';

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
