import {createIceProxy} from './udp_ice_proxy.mjs';

// Install before navigation. Only ICE candidates are rewritten; product
// signaling, signed authorization, DTLS and DataChannel handlers stay intact.
export async function installUdpFixture(context,{delayMs=0}={}) {
  const proxies=new Map();
  await context.exposeFunction('__fixtureIce',async({id,kind,value})=>{
    if(!proxies.has(id))proxies.set(id,createIceProxy().then(proxy=>{proxy.setDelay(delayMs);return proxy;}));
    const proxy=await proxies.get(id);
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
    async drop(value){for(const pending of proxies.values())(await pending).setDrop(value);},
    async loss(percent,seed=1){for(const pending of proxies.values())(await pending).setLoss(percent,seed);},
    async rate(bitsPerSecond,queueBytes){for(const pending of proxies.values())(await pending).setRate(bitsPerSecond,queueBytes);},
    async stats(){return Promise.all([...proxies.values()].map(async pending=>{
      const proxy=await pending;return {...proxy.stats,endpoints:proxy.endpoints()};
    }));},
    async close(){await Promise.all([...proxies.values()].map(async pending=>(await pending).close()));},
  };
}
