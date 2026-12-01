import assert from 'node:assert/strict';
import {createIceProxy} from './udp_ice_proxy.mjs';

// Impair the client/TURN UDP leg, preserving authenticated TURN messages and
// actual relay candidates. Only the isolated server on this local interface is allowed.
export async function installTurnUdpFixture(context,{delayMs=0}={}){
  const proxies=new Map();
  const roles=new Map();
  const pacingGroup={toBrowser:0,toNative:0};
  const droppedRoles=new Set();
  let lossPercent=0,lossSeed=1,dropping=false,rateBps=0,queueLimit=128*1024,closed=false;
  await context.exposeFunction('__fixtureTurnRole',async({id,role})=>{
    assert(!closed&&Number.isSafeInteger(id)&&id>0&&['interactive','bulk','media'].includes(role),
      'invalid TURN fixture role');
    assert(!roles.has(id)||roles.get(id)===role,'TURN fixture role changed');
    roles.set(id,role);
    if(proxies.has(id))(await proxies.get(id)).setDrop(dropping||droppedRoles.has(role));
  });
  await context.exposeFunction('__fixtureTurnConfiguration',async({id,configuration})=>{
    assert(!closed,'TURN fixture closed');
    assert(!proxies.has(id),'duplicate TURN fixture peer');
    const urls=configuration.iceServers.flatMap(server=>
      Array.isArray(server.urls)?server.urls:[server.urls]);
    const parsed=urls.map(url=>/^turn:([0-9.]+):([0-9]+)\?transport=udp$/.exec(url));
    assert(parsed.length>0&&parsed.every(Boolean),'fixture requires explicit UDP TURN URLs');
    assert(parsed.every(row=>row[1]===parsed[0][1]&&row[2]===parsed[0][2]),
      'fixture requires one approved TURN listener');
    const pending=createIceProxy({turnTargetPort:Number(parsed[0][2]),pacingGroup});
    proxies.set(id,pending);
    const proxy=await pending;
    assert(!closed,'TURN fixture closed');
    proxy.setDelay(delayMs);
    proxy.setLoss(lossPercent,lossSeed);
    proxy.setDrop(dropping||droppedRoles.has(roles.get(id)));
    proxy.setRate(rateBps,queueLimit);
    assert(parsed[0][1]===proxy.host,'fixture TURN listener must be local');
    const url=`turn:${proxy.host}:${proxy.endpoints().b.port}?transport=udp`;
    return {...configuration,iceServers:configuration.iceServers.map(server=>
      ({...server,urls:Array.isArray(server.urls)?server.urls.map(()=>url):url}))};
  });
  await context.addInitScript(()=>{
    const Original=window.RTCPeerConnection;let next=0;
    window.RTCPeerConnection=class extends Original{
      constructor(configuration){
        super({...configuration,iceServers:[]});
        this.fixturePeerId=++next;
        this.fixtureReady=window.__fixtureTurnConfiguration({id:this.fixturePeerId,configuration})
          .then(value=>this.setConfiguration(value));
        // createOffer observes failures; suppress an early unhandled rejection.
        this.fixtureReady.catch(()=>{});
      }
      createDataChannel(label,options){
        const channel=super.createDataChannel(label,options);
        const role=String(label).slice('raccess.carrier-lanes.v1:'.length);
        if(options?.protocol==='raccess.carrier-lanes.v1'&&
          label==='raccess.carrier-lanes.v1:'+role&&['interactive','bulk','media'].includes(role)){
          this.fixtureRoleReady=window.__fixtureTurnRole({id:this.fixturePeerId,role});
          this.fixtureRoleReady.catch(()=>{});
        }
        return channel;
      }
      async createOffer(...args){await this.fixtureReady;await this.fixtureRoleReady;return super.createOffer(...args);}
    };
  });
  return {
    async loss(percent,seed=1){
      assert(Number.isFinite(percent)&&percent>=0&&percent<=100);
      assert(Number.isInteger(seed)&&seed>0&&seed<=0xffffffff);
      lossPercent=percent;lossSeed=seed;
      for(const pending of proxies.values())(await pending).setLoss(percent,seed);
    },
    async drop(value){
      assert(typeof value==='boolean');dropping=value;
      for(const [id,pending] of proxies)(await pending).setDrop(value||droppedRoles.has(roles.get(id)));
    },
    async dropRole(role,value){
      assert(!closed&&['interactive','bulk','media'].includes(role)&&typeof value==='boolean','invalid TURN role outage');
      if(value)droppedRoles.add(role);else droppedRoles.delete(role);
      let affected=0;
      for(const [id,pending] of proxies)if(roles.get(id)===role){
        (await pending).setDrop(dropping||value);affected++;
      }
      return affected;
    },
    async rate(bitsPerSecond,queueBytes=128*1024){
      assert(Number.isSafeInteger(bitsPerSecond)&&bitsPerSecond>=0&&bitsPerSecond<=200_000_000);
      assert(Number.isSafeInteger(queueBytes)&&queueBytes>=16*1024&&queueBytes<=512*1024);
      rateBps=bitsPerSecond;queueLimit=queueBytes;
      pacingGroup.toBrowser=pacingGroup.toNative=performance.now();
      for(const pending of proxies.values())(await pending).setRate(bitsPerSecond,queueBytes);
    },
    async stats(){return Promise.all([...proxies].map(async([id,pending])=>{
      const proxy=await pending;
      const {clock,profile,buffers}=proxy.endpoints();
      return {fixturePeer:id,role:roles.get(id)??null,...structuredClone(proxy.stats),endpoints:{clock,profile,buffers}};
    }));},
    async close(){
      if(closed)return;
      closed=true;
      await Promise.all([...proxies.values()].map(async pending=>(await pending).close()));
    },
  };
}
