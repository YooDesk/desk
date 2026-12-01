import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import test from 'node:test';
import vm from 'node:vm';

const source=await readFile(new URL('../../browser_static/app.js',import.meta.url),'utf8');
const start=source.indexOf('  function retireMediaStream('),end=source.indexOf('  // protobuf',start);
assert(start>=0&&end>start);
const tick=()=>new Promise(setImmediate);

function fixture({automaticClose=true,open}={}){
  const calls=[],restarts=[],timers=new Set(),input=new AbortController();
  class Stream extends EventTarget{
    readyState=1;media=false;url='wss://example.test/desk/stream';closes=0;
    close(){this.closes++;this.readyState=2;if(automaticClose)this.finish();}
    abort(){this.close();}
    finish(){this.readyState=3;this.dispatchEvent(new Event('close'));}
  }
  const original=new Stream(),events={},state={stream:original,sessionId:'original',events,inputController:input,
    mediaReopenSupported:true};
  const scope=vm.createContext({state,WebSocket:{OPEN:1,CLOSED:3,mediaAvailable:false},
    AbortController,connectionWanted:true,connectionGeneration:4,mediaDisabled:false,
    mediaUpgradeAttempted:false,mediaRecoveryController:null,window:{__yoodeskDesk:{}},
    setTimeout(fn,ms){const id=setTimeout(fn,ms);timers.add(id);return id;},
    clearTimeout(id){timers.delete(id);clearTimeout(id);},resetDecoder(){},
    ensureGeneration(generation){if(generation!==scope.connectionGeneration)throw new DOMException('stale','AbortError');},
    restartConnection(...args){restarts.push(args);},
    async openStream(url,generation,signal,reliableOnly){
      calls.push({url,generation,reliableOnly});signal.throwIfAborted();
      if(open)await open(reliableOnly);
      state.stream={readyState:1,media:!reliableOnly,close(){}};
    }});
  vm.runInContext(source.slice(start,end),scope);
  return {scope,state,original,events,input,calls,restarts,timers};
}

test('reliable first picture stays until late media is available, then upgrades the same business',async()=>{
  const f=fixture();f.scope.maybeUpgradeMediaStream();assert.equal(f.original.closes,0);
  f.scope.WebSocket.mediaAvailable=true;f.scope.maybeUpgradeMediaStream();await tick();
  assert.equal(f.original.closes,1);assert.equal(f.calls.length,1);assert.equal(f.calls[0].reliableOnly,false);
  assert.equal(f.state.sessionId,'original');assert.equal(f.state.events,f.events);assert(!f.input.signal.aborted);
  assert.equal(f.scope.window.__yoodeskDesk.mediaUpgrades,1);
  assert.equal(f.scope.window.__yoodeskDesk.mediaUpgradePreservedBusiness,true);
  assert.equal(f.restarts.length,0);assert.equal(f.timers.size,0);
});

test('old video must close before a new subscription; repeated heartbeats cannot duplicate promotion',async()=>{
  const f=fixture({automaticClose:false});f.scope.WebSocket.mediaAvailable=true;
  f.scope.maybeUpgradeMediaStream();f.scope.maybeUpgradeMediaStream();await tick();assert.equal(f.calls.length,0);
  assert.equal(f.original.closes,1);f.original.finish();await tick();
  f.scope.maybeUpgradeMediaStream();await tick();assert.equal(f.calls.length,1);assert.equal(f.timers.size,0);
});

test('a failed media promotion falls back to reliable video without replacing business or input',async()=>{
  const f=fixture({open:async reliable=>{if(!reliable)throw new Error('media failed');}});
  f.scope.WebSocket.mediaAvailable=true;f.scope.maybeUpgradeMediaStream();await tick();
  assert.deepEqual(f.calls.map(call=>call.reliableOnly),[false,true]);
  assert.equal(f.state.sessionId,'original');assert(!f.input.signal.aborted);assert.equal(f.restarts.length,0);
  assert.equal(f.scope.mediaDisabled,true);assert.equal(f.timers.size,0);
});

test('stopping while retiring the old stream cannot open a replacement for the stale generation',async()=>{
  const f=fixture({automaticClose:false});f.scope.WebSocket.mediaAvailable=true;f.scope.maybeUpgradeMediaStream();
  f.scope.connectionWanted=false;f.scope.connectionGeneration++;
  f.scope.mediaRecoveryController.abort();await tick();f.original.finish();await tick();
  assert.equal(f.calls.length,0);assert.equal(f.restarts.length,0);assert.equal(f.timers.size,0);
});

test('explicit media failure and unavailable or stopped transports do not trigger promotion',()=>{
  for(const field of ['mediaDisabled','connectionWanted']){
    const f=fixture();f.scope.WebSocket.mediaAvailable=true;f.scope[field]=field==='mediaDisabled';
    f.scope.maybeUpgradeMediaStream();assert.equal(f.original.closes,0);assert.equal(f.calls.length,0);
  }
});

test('authorization denial is not retried as a reliable video subscription',async()=>{
  const f=fixture({open:async()=>{throw Object.assign(new Error('denied'),{status:403});}});
  f.scope.WebSocket.mediaAvailable=true;f.scope.maybeUpgradeMediaStream();await tick();
  assert.equal(f.calls.length,1);assert.equal(f.restarts.length,1);assert.equal(f.timers.size,0);
});

test('older transport sockets keep their reliable stream rather than attempting an unsafe replacement',()=>{
  const f=fixture();f.scope.WebSocket.mediaAvailable=true;f.original.abort=undefined;
  f.scope.maybeUpgradeMediaStream();assert.equal(f.original.closes,0);assert.equal(f.calls.length,0);
});

test('a server without explicit stream re-subscription support keeps its reliable video',()=>{
  const f=fixture();f.scope.WebSocket.mediaAvailable=true;delete f.state.mediaReopenSupported;
  f.scope.maybeUpgradeMediaStream();assert.equal(f.original.closes,0);assert.equal(f.calls.length,0);
});
