// Calibrate a fixed-peer UDP loss proxy against the real Native UDP
// carrier. This is opaque-byte transport evidence, not product authorization/FPS.
import {spawn} from 'node:child_process';
import {createInterface} from 'node:readline';
import {createServer} from 'node:http';
import {once} from 'node:events';
import {writeFile,mkdir} from 'node:fs/promises';
import {resolve,dirname} from 'node:path';
import assert from 'node:assert/strict';
import {createIceProxy} from './udp_ice_proxy.mjs';
import {chromium} from '../../gateway/frontend/node_modules/playwright/index.mjs';

const binary=process.argv[2];
if(!binary||!process.argv[3])throw new Error('Native probe binary and JSON output required');
const output=resolve(process.argv[3]);
const proxy=await createIceProxy();
const delayMs=Number(process.env.DESK_ACCEPTANCE_UDP_DELAY_MS||0);proxy.setDelay(delayMs);
const report={v:1,scope:'same-machine real Native/Chromium WebRTC UDP packet-loss calibration; synthetic bytes, not authorization or desktop FPS',passed:false};
const server=createServer((request,response)=>{response.setHeader('Cache-Control','no-store');
  response.end(request.url==='/control'?'control-ok':'<!doctype html><title>UDP loss calibration</title>');});
server.listen(0,'127.0.0.1');await once(server,'listening');
const origin='http://127.0.0.1:'+server.address().port;
const browser=await chromium.launch({channel:'msedge',headless:true,args:['--disable-features=WebRtcHideLocalIpsWithMdns']});
const child=spawn(resolve(binary),['--legacy'],{stdio:['pipe','pipe','pipe'],windowsHide:true});
const childDone=once(child,'exit');const lines=createInterface({input:child.stdout});
let signalChain=Promise.resolve(),stderr='';
child.stderr.on('data',data=>{stderr=(stderr+data).slice(-4096);});
const send=value=>{if(value.type==='offer')value={...value,sdp:proxy.sdp(value.sdp,'browser')};
  if(child.stdin.writable)child.stdin.write(JSON.stringify(value)+'\n');};
const page=await browser.newPage();
lines.on('line',line=>{
  let value=JSON.parse(line);
  if(value.type==='answer')value={...value,sdp:proxy.sdp(value.sdp,'native')};
  if(value.type==='candidate'){
    const candidate=proxy.rewrite(value.candidate.candidate,'native');
    if(!candidate)return;
    value={...value,candidate:{...value.candidate,candidate}};
  }
  if(value.type==='answer'||value.type==='candidate')signalChain=signalChain.then(()=>page.evaluate(value=>window.nativeSignal(value),value));
});
try{
  await page.goto(origin);
  await page.exposeFunction('sendNative',send);
  await page.evaluate(async()=>{
    const pc=window.pc=new RTCPeerConnection({iceServers:[]});
    const pending=[];let remote=false;
    window.nativeSignal=async value=>{
      if(value.type==='answer'){
        await pc.setRemoteDescription({type:'answer',sdp:value.sdp});remote=true;
        for(const candidate of pending.splice(0))await pc.addIceCandidate(candidate);
      }else if(remote)await pc.addIceCandidate(value.candidate);
      else pending.push(value.candidate);
    };
    const dc=window.dc=pc.createDataChannel('raccess.data.v2',{ordered:true,protocol:'raccess.data.v2'});
    dc.binaryType='arraybuffer';window.received=[];window.ready=false;
    dc.onopen=()=>dc.send(new TextEncoder().encode('TEST'));
    dc.onmessage=({data})=>{
      const bytes=new Uint8Array(data);
      if(!window.ready){
        if(new TextDecoder().decode(bytes)!=='OKAY')throw new Error('Native marker mismatch');
        window.ready=true;return;
      }
      for(const byte of bytes)window.received.push(byte);
    };
    await pc.setLocalDescription(await pc.createOffer());
    if(pc.iceGatheringState!=='complete')await new Promise(resolve=>pc.addEventListener('icegatheringstatechange',()=>{if(pc.iceGatheringState==='complete')resolve();}));
    await window.sendNative({type:'offer',sdp:pc.localDescription.sdp});
  });
  await page.waitForFunction(()=>window.ready,null,{timeout:15000});await signalChain;
  report.pair=await page.evaluate(async()=>{
    const stats=await pc.getStats(),transport=[...stats.values()].find(value=>value.type==='transport'&&value.selectedCandidatePairId);
    const pair=stats.get(transport.selectedCandidatePairId),local=stats.get(pair.localCandidateId),remote=stats.get(pair.remoteCandidateId);
    return {local:local.candidateType,remote:remote.candidateType,protocol:local.protocol};
  });
  assert.equal(report.pair.protocol,'udp');
  const echoStarted=performance.now();
  await page.evaluate(()=>dc.send(Uint8Array.of(1,2,3,4)));
  await page.waitForFunction(()=>received.length===4,null,{timeout:5000});
  report.delayCalibration={oneWayMs:delayMs,echoMs:performance.now()-echoStarted};
  assert(report.delayCalibration.echoMs>=2*delayMs,'UDP delay was bypassed');
  assert(report.delayCalibration.echoMs<=2*delayMs+250,'UDP delay exceeded calibration tolerance');
  assert.deepEqual(await page.evaluate(()=>received.splice(0)),[1,2,3,4]);
  const dropsBefore=proxy.stats.dropped;
  proxy.setDrop(true);report.profile={method:'fixed-peer opaque UDP proxy',packetLoss:100};
  await page.evaluate(()=>{window.sentAt=performance.now();dc.send(Uint8Array.from({length:4096},(_,i)=>i%251));});
  await page.waitForTimeout(800);
  report.duringDrop=await page.evaluate(async()=>{
    const at=performance.now(),response=await fetch('/control',{cache:'no-store'});
    return {received:received.length,buffered:dc.bufferedAmount,state:pc.connectionState,httpOK:response.ok&&(await response.text())==='control-ok',httpMs:performance.now()-at};
  });
  report.duringDrop.proxy={...proxy.stats};
  assert(proxy.stats.dropped>dropsBefore,'proxy did not observe dropped UDP packets');
  assert.equal(report.duringDrop.received,0,'WebRTC packet drop did not stop UDP delivery');
  assert.equal(report.duringDrop.httpOK,true,'WebRTC loss incorrectly blocked the HTTP control check');
  assert.equal(report.duringDrop.state,'connected');
  proxy.setDrop(false);
  await page.waitForFunction(()=>received.length===4096,null,{timeout:12000});
  report.recovered=await page.evaluate(()=>({received:received.length,elapsedMs:performance.now()-sentAt,
    exact:received.every((value,i)=>value===i%251),state:pc.connectionState}));
  assert.equal(report.recovered.exact,true);assert.equal(report.recovered.state,'connected');
  assert(report.recovered.elapsedMs>=800);
  report.passed=true;
}catch(error){report.error=error.message;process.exitCode=1;}
finally{
  send({type:'stop'});
  const exit=await Promise.race([childDone,new Promise(resolve=>setTimeout(()=>{child.kill();resolve([-1]);},5000).unref())]);
  report.nativeExit=exit[0];
  if(exit[0]!==0){report.passed=false;report.nativeFailure=stderr;process.exitCode=1;}
  report.proxy={...proxy.stats,endpoints:proxy.endpoints()};
  lines.close();await browser.close();await proxy.close();await new Promise(resolve=>server.close(resolve));
  await mkdir(dirname(output),{recursive:true});await writeFile(output,JSON.stringify(report,null,2));
  console.log(JSON.stringify({passed:report.passed,pair:report.pair,duringDrop:report.duringDrop,recovered:report.recovered,error:report.error}));
}
