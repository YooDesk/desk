import assert from 'node:assert/strict';
import test from 'node:test';
import {networkInterfaces} from 'node:os';
import dgram from 'node:dgram';
import {once} from 'node:events';
import {setTimeout as delay} from 'node:timers/promises';
import {installTurnUdpFixture} from './browser_turn_udp_fixture.mjs';

const host=()=>Object.values(networkInterfaces()).flat().find(row=>row.family==='IPv4'&&!row.internal).address;
function context(){
  const functions={};let script;
  return {functions,get script(){return script;},
    async exposeFunction(name,fn){functions[name]=fn;},async addInitScript(fn){script=fn;}};
}

test('TURN role peers share the same per-direction link budget',{timeout:5000},async()=>{
  const ctx=context(),fixture=await installTurnUdpFixture(ctx),server=dgram.createSocket('udp4'),clients=[];
  try{
    server.bind(0,host());await once(server,'listening');
    const routes=[];
    for(const id of [1,2]){
      const client=dgram.createSocket('udp4');clients.push(client);
      client.bind(0,host());await once(client,'listening');
      const configuration=await ctx.functions.__fixtureTurnConfiguration({id,
        configuration:{iceServers:[{urls:`turn:${host()}:${server.address().port}?transport=udp`}]}});
      routes.push(Number(/:([0-9]+)\?/.exec(configuration.iceServers[0].urls)[1]));
    }
    await fixture.rate(80_000,65536);
    const started=performance.now();let received=0,lastAt=0;
    server.on('message',(data,peer)=>{
      assert.equal(data.length,1000);received++;lastAt=performance.now()-started;
      server.send(data,peer.port,peer.address);
    });
    const replies=Promise.all(clients.map(client=>new Promise(resolve=>{
      let count=0;client.on('message',data=>{assert.equal(data.length,1000);if(++count===6)resolve();});
    })));
    const packet=Buffer.alloc(1000);packet.writeUInt32BE(0x2112a442,4);
    for(let i=0;i<clients.length;i++)for(let n=0;n<6;n++)clients[i].send(packet,routes[i],host());
    await replies;
    assert.equal(received,12);assert(lastAt>=950,'TURN peers multiplied the configured link rate');
    assert(performance.now()-started<1900,'opposite directions must retain independent link credit');
  }finally{for(const client of clients)client.close();server.close();await fixture.close();}
});
test('transparent browser fixture configures the proxy before gathering and retains credentials',async()=>{
  const ctx=context(),fixture=await installTurnUdpFixture(ctx),previous=globalThis.window;
  class Peer{
    constructor(configuration){this.initial=configuration;}
    createDataChannel(){return {};}
    setConfiguration(configuration){this.configuration=configuration;}
    async createOffer(){return {type:'offer',configuration:this.configuration};}
  }
  globalThis.window={RTCPeerConnection:Peer,...ctx.functions};
  try{
    ctx.script();
    const original={iceTransportPolicy:'relay',iceServers:[{urls:`turn:${host()}:3478?transport=udp`,
      username:'fixture-user',credential:'fixture-secret'}]};
    const peer=new window.RTCPeerConnection(original);
    peer.createDataChannel('raccess.carrier-lanes.v1:interactive',{protocol:'other'});
    assert.equal((await fixture.stats())[0]?.role??null,null);
    peer.createDataChannel('raccess.carrier-lanes.v1:interactive',{protocol:'raccess.carrier-lanes.v1'});
    assert.deepEqual(peer.initial.iceServers,[]);
    const offer=await peer.createOffer();
    assert.equal(offer.configuration.iceTransportPolicy,'relay');
    assert.equal(offer.configuration.iceServers[0].credential,'fixture-secret');
    assert.equal(offer.configuration.iceServers[0].username,'fixture-user');
    assert.notEqual(offer.configuration.iceServers[0].urls,original.iceServers[0].urls);
    assert.equal((await fixture.stats()).length,1);
    assert.equal((await fixture.stats())[0].role,'interactive');
    assert.deepEqual(Object.keys((await fixture.stats())[0].endpoints).sort(),['buffers','clock','profile']);
    await assert.rejects(ctx.functions.__fixtureTurnRole({id:peer.fixturePeerId,role:'bulk'}),/changed/);
  }finally{globalThis.window=previous;await fixture.close();}
});
test('TURN fixture rejects alternate remote servers and transports',async()=>{
  const ctx=context(),fixture=await installTurnUdpFixture(ctx);
  try{
    for(const [id,url] of [[1,'turn:192.0.2.1:3478?transport=udp'],
      [2,`turn:${host()}:3478?transport=tcp`],[3,'stun:192.0.2.1:3478']]){
      await assert.rejects(ctx.functions.__fixtureTurnConfiguration({id,configuration:{iceServers:[{urls:url}]}}));
    }
  }finally{await fixture.close();}
});

test('replacement peers inherit active loss, outage and pacing instead of escaping the weak network',{timeout:5000},async()=>{
  const ctx=context(),fixture=await installTurnUdpFixture(ctx,{delayMs:50});
  const server=dgram.createSocket('udp4'),client=dgram.createSocket('udp4');
  try{
    server.bind(0,'0.0.0.0');await once(server,'listening');
    const configuration={iceServers:[{urls:`turn:${host()}:${server.address().port}?transport=udp`}]};
    await ctx.functions.__fixtureTurnConfiguration({id:1,configuration});
    await fixture.loss(5,7823);await fixture.drop(true);await fixture.rate(5_000_000,65536);
    const second=await ctx.functions.__fixtureTurnConfiguration({id:2,configuration});
    for(const row of await fixture.stats())assert.deepEqual(row.endpoints.profile,
      {delayMs:50,rateBps:5_000_000,queueBytes:65536,lossPercent:5});
    const port=Number(/:([0-9]+)\?/.exec(second.iceServers[0].urls)[1]);
    const request=Buffer.alloc(20);request.writeUInt16BE(3);request.writeUInt32BE(0x2112a442,4);
    client.bind(0,host());await once(client,'listening');client.send(request,port,host());
    let rows;
    for(let i=0;i<100;i++){
      rows=await fixture.stats();
      if(rows[1].directions.toNative.forcedDropped===1)break;
      await delay(10);
    }
    assert.equal(rows[1].directions.toNative.forcedDropped,1);
    assert.equal(rows[1].forwarded,0);
    await fixture.loss(0);await fixture.drop(false);await fixture.rate(0);
    await ctx.functions.__fixtureTurnConfiguration({id:3,configuration});
    assert.equal((await fixture.stats())[2].endpoints.profile.lossPercent,0);
    assert.equal((await fixture.stats())[2].endpoints.profile.rateBps,0);
    await fixture.close();
    await assert.rejects(ctx.functions.__fixtureTurnConfiguration({id:4,configuration}),/closed/);
  }finally{client.close();server.close();await fixture.close();}
});

test('a media-only outage leaves bulk UDP forwarding available',{timeout:5000},async()=>{
  const ctx=context(),fixture=await installTurnUdpFixture(ctx);
  const server=dgram.createSocket('udp4'),clients=[dgram.createSocket('udp4'),dgram.createSocket('udp4')];
  try{
    server.bind(0,'0.0.0.0');await once(server,'listening');
    const configuration={iceServers:[{urls:`turn:${host()}:${server.address().port}?transport=udp`}]};
    const entries=[];
    for(const [index,role] of ['media','bulk'].entries()){
      await ctx.functions.__fixtureTurnRole({id:index+1,role});
      entries.push(await ctx.functions.__fixtureTurnConfiguration({id:index+1,configuration}));
      clients[index].bind(0,host());await once(clients[index],'listening');
    }
    assert.equal(await fixture.dropRole('media',true),1);
    const request=Buffer.alloc(20);request.writeUInt16BE(3);request.writeUInt32BE(0x2112a442,4);
    const received=once(server,'message');
    for(let i=0;i<2;i++)clients[i].send(request,Number(/:([0-9]+)\?/.exec(entries[i].iceServers[0].urls)[1]),host());
    assert.deepEqual((await received)[0],request);
    let rows;
    for(let i=0;i<100;i++){
      rows=await fixture.stats();if(rows[0].directions.toNative.forcedDropped)break;await delay(10);
    }
    assert.equal(rows[0].directions.toNative.forcedDropped,1);assert.equal(rows[0].forwarded,0);
    assert.equal(rows[1].dropped,0);assert.equal(rows[1].forwarded,1);
    await fixture.dropRole('media',false);
    const restored=once(server,'message');
    clients[0].send(request,Number(/:([0-9]+)\?/.exec(entries[0].iceServers[0].urls)[1]),host());
    await restored;
  }finally{for(const client of clients)client.close();server.close();await fixture.close();}
});
