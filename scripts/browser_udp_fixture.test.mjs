import test from 'node:test';
import assert from 'node:assert/strict';
import dgram from 'node:dgram';
import {once} from 'node:events';
import {networkInterfaces} from 'node:os';
import {setTimeout as delay} from 'node:timers/promises';
import {installUdpFixture} from './browser_udp_fixture.mjs';

test('role peers share one paced link per direction',{timeout:5000},async()=>{
  const functions={},context={async exposeFunction(name,fn){functions[name]=fn;},async addInitScript(){}};
  const fixture=await installUdpFixture(context),sockets=[],links=[];
  const host=Object.values(networkInterfaces()).flat().find(row=>row.family==='IPv4'&&!row.internal).address;
  try{
    for(const id of [1,2]){
      const browser=dgram.createSocket('udp4'),native=dgram.createSocket('udp4');
      sockets.push(browser,native);
      for(const socket of [browser,native]){socket.bind(0,host);await once(socket,'listening');}
      const value=port=>({candidate:`candidate:1 1 udp 1 ${host} ${port} typ host`});
      const local=await functions.__fixtureIce({id,kind:'local',value:value(browser.address().port)});
      const remote=await functions.__fixtureIce({id,kind:'remote',value:value(native.address().port)});
      links.push({browser,native,toBrowser:Number(local.candidate.split(' ')[5]),toNative:Number(remote.candidate.split(' ')[5])});
    }
    await fixture.rate(80_000,65536);
    const arrivals={browser:[],native:[]},started=performance.now();
    const complete=Promise.all(links.flatMap(link=>['browser','native'].map(side=>new Promise(resolve=>{
      let received=0;
      link[side].on('message',data=>{
        assert.equal(data.length,1000);arrivals[side].push(performance.now()-started);
        if(++received===6)resolve();
      });
    }))));
    for(const link of links)for(let i=0;i<6;i++){
      link.native.send(Buffer.alloc(1000),link.toBrowser,host);
      link.browser.send(Buffer.alloc(1000),link.toNative,host);
    }
    await complete;
    for(const side of ['browser','native']){
      assert.equal(arrivals[side].length,12);
      assert(Math.max(...arrivals[side])>=950,'two peers multiplied the configured link rate');
    }
    assert(performance.now()-started<2500,'opposite directions must have independent credit');
  }finally{for(const socket of sockets)socket.close();await fixture.close();}
});

test('late direct peers remain subject to active UDP loss, outage and pacing',{timeout:5000},async()=>{
  const functions={},context={async exposeFunction(name,fn){functions[name]=fn;},async addInitScript(){}};
  const fixture=await installUdpFixture(context,{delayMs:50});
  const host=Object.values(networkInterfaces()).flat().find(row=>row.family==='IPv4'&&!row.internal).address;
  const server=dgram.createSocket('udp4'),client=dgram.createSocket('udp4');
  try{
    server.bind(0,host);client.bind(0,host);await Promise.all([once(server,'listening'),once(client,'listening')]);
    await fixture.loss(5,7823);await fixture.drop(true);await fixture.rate(5_000_000,65536);
    await functions.__fixtureIceRole({id:2,role:'bulk'});
    const value=port=>({candidate:`candidate:1 1 udp 1 ${host} ${port} typ host`});
    await functions.__fixtureIce({id:2,kind:'local',value:value(client.address().port)});
    const remote=await functions.__fixtureIce({id:2,kind:'remote',value:value(server.address().port)});
    assert.deepEqual((await fixture.stats())[0].endpoints.profile,
      {delayMs:50,rateBps:5_000_000,queueBytes:65536,lossPercent:5});
    assert.equal((await fixture.stats())[0].role,'bulk');
    assert.deepEqual(Object.keys((await fixture.stats())[0].endpoints).sort(),['buffers','clock','profile']);
    await assert.rejects(functions.__fixtureIceRole({id:2,role:'media'}),/changed/);
    client.send(Buffer.from('fixture-probe'),Number(remote.candidate.split(' ')[5]),host);
    let rows;
    for(let i=0;i<100;i++){
      rows=await fixture.stats();if(rows[0].directions.toNative.forcedDropped===1)break;await delay(10);
    }
    assert.equal(rows[0].directions.toNative.forcedDropped,1);assert.equal(rows[0].forwarded,0);
    await fixture.loss(0);await fixture.drop(false);await fixture.rate(0);
    await functions.__fixtureIce({id:3,kind:'local',value:value(client.address().port)});
    assert.equal((await fixture.stats())[1].endpoints.profile.lossPercent,0);
    await fixture.close();
    await assert.rejects(functions.__fixtureIce({id:4,kind:'local',value:value(client.address().port)}),/closed/);
  }finally{client.close();server.close();await fixture.close();}
});
