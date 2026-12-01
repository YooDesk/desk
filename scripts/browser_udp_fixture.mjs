import {createIceProxy} from './udp_ice_proxy.mjs';
import assert from 'node:assert/strict';

// Install before navigation. Only ICE candidates are rewritten; product
// signaling, signed authorization, DTLS and DataChannel handlers stay intact.
export async function installUdpFixture(context,{delayMs=0}={}) {
  const proxies=new Map();
  const roles=new Map();
  // All role peers traverse one link per direction, including late peers.
  const pacingGroup={toBrowser:0,toNative:0};
  let lossPercent=0,lossSeed=1,dropping=false,rateBps=0,queueLimit=128*1024,closed=false;
  await context.exposeFunction('__fixtureIceRole',async({id,role})=>{
    assert(!closed&&Number.isSafeInteger(id)&&id>0&&['interactive','bulk','media'].includes(role),
      'invalid UDP fixture role');
    assert(!roles.has(id)||roles.get(id)===role,'UDP fixture role changed');
    roles.set(id,role);
  });
  await context.exposeFunction('__fixtureIce',async({id,kind,value})=>{
    assert(!closed,'UDP fixture closed');
    if(!proxies.has(id))proxies.set(id,createIceProxy({pacingGroup}).then(proxy=>{
      proxy.setDelay(delayMs);proxy.setLoss(lossPercent,lossSeed);
      proxy.setDrop(dropping);proxy.setRate(rateBps,queueLimit);return proxy;
    }));
    const proxy=await proxies.get(id);
    assert(!closed,'UDP fixture closed');
    if(kind==='sdp')return proxy.sdp(value,'native');
    if(!value?.candidate)return value;
    const candidate=proxy.rewrite(value.candidate,kind==='local'?'browser':'native');
    return candidate?{...value,candidate}:null;
  });
  await context.addInitScript(()=>{
    const Original=window.RTCPeerConnection;
    let next=0;
    window.RTCPeerConnection=class extends Original {
      constructor(...args){super(...args);this.fixtureId=++next;this.fixtureListeners=new WeakMap();this.fixtureChain=Promise.resolve();}
      createDataChannel(label,options){
        const channel=super.createDataChannel(label,options);
        const role=String(label).slice('raccess.carrier-lanes.v1:'.length);
        if(options?.protocol==='raccess.carrier-lanes.v1'&&
          label==='raccess.carrier-lanes.v1:'+role&&['interactive','bulk','media'].includes(role)){
          this.fixtureRoleReady=window.__fixtureIceRole({id:this.fixtureId,role});
          this.fixtureRoleReady.catch(()=>{});
        }
        return channel;
      }
      async createOffer(...args){await this.fixtureRoleReady;return super.createOffer(...args);}
      addEventListener(type,listener,options){
        if(type!=='icecandidate'||typeof listener!=='function')return super.addEventListener(type,listener,options);
        const wrapped=event=>{
          this.fixtureChain=this.fixtureChain.then(async()=>{
            const value=event.candidate?.toJSON()??null;
            const changed=await window.__fixtureIce({id:this.fixtureId,kind:'local',value});
            if(value&&!changed)return;
            listener.call(this,{candidate:changed?new RTCIceCandidate(changed):null});
          });
        };
        this.fixtureListeners.set(listener,wrapped);return super.addEventListener(type,wrapped,options);
      }
      removeEventListener(type,listener,options){return super.removeEventListener(type,this.fixtureListeners.get(listener)||listener,options);}
      async setRemoteDescription(value){
        const sdp=await window.__fixtureIce({id:this.fixtureId,kind:'sdp',value:value.sdp});
        return super.setRemoteDescription({...value,sdp});
      }
      async addIceCandidate(value){
        const changed=await window.__fixtureIce({id:this.fixtureId,kind:'remote',value});
        if(value?.candidate&&!changed)return;
        return super.addIceCandidate(changed);
      }
    };
  });
  return {
    async drop(value){
      assert(typeof value==='boolean');dropping=value;
      for(const pending of proxies.values())(await pending).setDrop(value);
    },
    async loss(percent,seed=1){
      assert(Number.isFinite(percent)&&percent>=0&&percent<=100);
      assert(Number.isInteger(seed)&&seed>0&&seed<=0xffffffff);
      lossPercent=percent;lossSeed=seed;
      for(const pending of proxies.values())(await pending).setLoss(percent,seed);
    },
    async rate(bitsPerSecond,queueBytes=128*1024){
      assert(Number.isSafeInteger(bitsPerSecond)&&bitsPerSecond>=0&&bitsPerSecond<=200_000_000);
      assert(Number.isSafeInteger(queueBytes)&&queueBytes>=16*1024&&queueBytes<=512*1024);
      rateBps=bitsPerSecond;queueLimit=queueBytes;
      pacingGroup.toBrowser=pacingGroup.toNative=performance.now();
      for(const pending of proxies.values())(await pending).setRate(bitsPerSecond,queueBytes);
    },
    async stats(){return Promise.all([...proxies.entries()].map(async ([id,pending])=>{
      const proxy=await pending,{clock,profile,buffers}=proxy.endpoints();
      return {fixturePeer:id,role:roles.get(id)??null,...structuredClone(proxy.stats),endpoints:{clock,profile,buffers}};
    }));},
    async close(){
      if(closed)return;
      closed=true;
      await Promise.all([...proxies.values()].map(async pending=>(await pending).close()));
    },
  };
}
