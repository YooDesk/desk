// Explicitly generated synthetic fixtures only. No desktop capture or pixels saved.
import assert from 'node:assert/strict';
import {readFile,writeFile,access} from 'node:fs/promises';
import {resolve} from 'node:path';
import {createHash} from 'node:crypto';
import {chromium} from '../../gateway/frontend/node_modules/playwright/index.mjs';

const [directory,output]=process.argv.slice(2);
assert(directory&&output,'synthetic fixture directory and new report path required');
await access(output).then(()=>{throw new Error('preserve existing report');},error=>{
  if(error.code!=='ENOENT')throw error;
});
const raw=await readFile(resolve(directory,'manifest.json'));
const manifest=JSON.parse(raw);
assert.equal(manifest.sourceScope,'synthetic-av1-reference');
assert.equal(manifest.explicitReferenceControlConfigured,true);
assert(manifest.frames.length>0&&manifest.frames.length<=2000);
const frames=[];let bytes=0;
const fixtureHash=createHash('sha256').update(raw);
for(const frame of manifest.frames){
  assert.match(frame.file,/^av1-reference-\d{4}\.bin$/);
  const data=await readFile(resolve(directory,frame.file));bytes+=data.length;
  assert(bytes<=32*1024*1024);fixtureHash.update(data);
  frames.push({...frame,data:[...data]});
}
const source=await readFile(new URL('../browser_static/app.js',import.meta.url),'utf8');
const start=source.indexOf('  function readVarint('),end=source.indexOf('  // 输出间隔',start);
assert(start>=0&&end>start);
const report={scope:'synthetic AV1 explicit-reference sequence, Edge WebCodecs software preference, full versus omitted decode; no desktop, pacing, transport or quality claim',
  passed:false,fixtureSha256:fixtureHash.digest('hex'),decoderParserSha256:createHash('sha256').update(source.slice(start,end)).digest('hex'),
  frames:frames.length,omitted:frames.filter(frame=>frame.omitted).length,stage:'launch'};
let browser;
try{
  browser=await chromium.launch({channel:'msedge',headless:true});
  const page=await browser.newPage();
  await page.route('https://reference-probe.invalid/**',route=>route.fulfill({contentType:'text/html',body:'<!doctype html><title>Synthetic AV1 references</title>'}));
  await page.goto('https://reference-probe.invalid/');
  await page.addScriptTag({content:source.slice(start,end)});
  report.stage='decode';
  report.result=await page.evaluate(async({frames,width,height})=>{
    const diagnostic={phase:'config',submittedIndex:null,decoderErrors:[],copyErrors:{},pixelFormats:{}};
    try{
    const config=videoConfig(new Uint8Array(frames[0].data),'av1');
    if(!config||config.width!==width||config.height!==height)throw new Error('synthetic geometry mismatch');
    const requested={...config,hardwareAcceleration:'prefer-software',optimizeForLatency:true};
    const supported=await VideoDecoder.isConfigSupported(requested);
    if(!supported.supported)throw new Error('synthetic AV1 configuration unsupported');
    async function decode(omit){
      const images=new Map(),pending=[],errors=[];
      const decoder=new VideoDecoder({output(frame){
        pending.push((async()=>{
          try{
            const options={},data=new Uint8Array(frame.allocationSize(options));
            await frame.copyTo(data,options);
            diagnostic.pixelFormats[frame.format]=(diagnostic.pixelFormats[frame.format]||0)+1;
            const hash=new Uint8Array(await crypto.subtle.digest('SHA-256',data));
            if(images.has(frame.timestamp))throw new Error('duplicate synthetic timestamp');
            images.set(frame.timestamp,[frame.format,frame.codedWidth,frame.codedHeight,
              [...hash].map(byte=>byte.toString(16).padStart(2,'0')).join('')].join(':'));
          }catch(error){diagnostic.copyErrors[error.name]=(diagnostic.copyErrors[error.name]||0)+1;
          }finally{frame.close();}
        })());
      },error(error){errors.push(error.name);diagnostic.decoderErrors.push(error.name);}});
      try{
        decoder.configure(requested);
        const deadline=performance.now()+30000;
        for(const frame of frames){
          if(omit&&frame.omitted)continue;
          diagnostic.submittedIndex=frame.index;
          decoder.decode(new EncodedVideoChunk({type:frame.key?'key':'delta',timestamp:frame.ptsMs*1000,data:new Uint8Array(frame.data)}));
          // Keep this unpaced fixture's local decoder queue bounded.
          while(decoder.decodeQueueSize>=32){
            if(performance.now()>deadline)throw new Error('synthetic decode deadline');
            await new Promise(resolve=>setTimeout(resolve,0));
          }
        }
        await decoder.flush();await Promise.all(pending);
        if(errors.length)throw new Error('synthetic decoder error');
        if(Object.keys(diagnostic.copyErrors).length)throw new Error('synthetic frame copy failed');
        return images;
      }finally{
        if(decoder.state!=='closed')decoder.close();
        await Promise.allSettled(pending);
      }
    }
    diagnostic.phase='complete-decode';const complete=await decode(false);
    diagnostic.phase='omitted-decode';const omitted=await decode(true);
    const retained=frames.filter(frame=>!frame.omitted);
    const matches=retained.every(frame=>complete.has(frame.ptsMs*1000)&&omitted.has(frame.ptsMs*1000)&&
      complete.get(frame.ptsMs*1000)===omitted.get(frame.ptsMs*1000));
    return {supported:true,codec:config.codec,fullDecoded:complete.size,retainedDecoded:omitted.size,
      expectedRetained:retained.length,allRetainedPixelsMatch:matches,pixelFormats:diagnostic.pixelFormats};
    }catch(error){
      return {...diagnostic,failed:true,failureKind:error.name,
        safeReason:['synthetic geometry mismatch','synthetic AV1 configuration unsupported',
          'synthetic decode deadline','synthetic decoder error','synthetic frame copy failed',
          'duplicate synthetic timestamp'].find(reason=>error.message===reason)||'unclassified'};
    }
  },{frames,width:manifest.width,height:manifest.height});
  assert.equal(report.result.fullDecoded,frames.length,'complete synthetic sequence lost output');
  assert.equal(report.result.retainedDecoded,report.result.expectedRetained,'omitted sequence lost retained output');
  assert(report.result.allRetainedPixelsMatch,'omission changed retained synthetic pixels');
  report.passed=true;report.stage='complete';
}catch(error){
  report.failureKind=error.name;process.exitCode=1;
}finally{
  await browser?.close();
  await writeFile(output,JSON.stringify(report,null,2)+'\n',{flag:'wx'});
  console.log(JSON.stringify(report));
}
