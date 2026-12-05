// Only consumes explicitly generated synthetic SDK fixtures, never desktop data.
import assert from 'node:assert/strict';
import {readFile,writeFile} from 'node:fs/promises';
import {resolve} from 'node:path';
import {chromium} from '../../gateway/frontend/node_modules/playwright/index.mjs';

const [directory,output]=process.argv.slice(2);
const acceleration=process.argv[4]||'no-preference';
assert(['no-preference','prefer-software','prefer-hardware','recovery'].includes(acceleration));
if(!directory||!output)throw new Error('synthetic fixture directory and report path required');
const manifest=JSON.parse(await readFile(resolve(directory,'manifest.json'),'utf8'));
const fixtures=await Promise.all(manifest.map(async entry=>({...entry,messages:await Promise.all(entry.files.map(async file=>{
  assert.match(file,/^(h264|hevc|av1)-\d+\.protobuf$/);
  return Array.from(await readFile(resolve(directory,file)));
}))})));
const source=await readFile(new URL('../browser_static/app.js',import.meta.url),'utf8');
const start=source.indexOf('  function readVarint('),end=source.indexOf('  // 输出间隔',start);
assert(start>=0&&end>start);
const browser=await chromium.launch({channel:'msedge',headless:true});
try{
  const page=await browser.newPage();
  await page.route('https://codec-probe.invalid/**',route=>route.fulfill({contentType:'text/html',body:'<!doctype html><title>Synthetic native codecs</title>'}));
  await page.goto('https://codec-probe.invalid/');
  await page.addScriptTag({content:source.slice(start,end)});
  const decoderStart=source.indexOf('  function ensureDecoder('),decoderEnd=source.indexOf('  function handleFrame(',decoderStart);
  const resetStart=source.indexOf('  function resetDecoder()'),resetEnd=source.indexOf('  function refreshVideo()',resetStart);
  assert(decoderStart>=0&&decoderEnd>decoderStart&&resetStart>=0&&resetEnd>resetStart);
  await page.addScriptTag({content:`
    var state, canvas = new OffscreenCanvas(64,64), ctx = canvas.getContext('2d');
    function fitStage() {} function say() {} function focusDeskKeyboard() {}
    function recordVideoOutput() {} function el() { return {}; }
    function refreshVideo() { resetDecoder(); }
    ${source.slice(decoderStart,decoderEnd)}
    ${source.slice(resetStart,resetEnd)}
  `});
  const results=await page.evaluate(async ({fixtures,acceleration})=>{
    const results=[];
    for(const fixture of fixtures){
      const result={format:fixture.format,messages:fixture.messages.length,records:fixture.records,decoded:0,supported:false};
      if(fixture.normalizedBatches)result.normalizedBatches=fixture.normalizedBatches;
      if(fixture.freshKeyStart)result.freshKeyStart=true;
      let decoder;
      try{
        const frames=fixture.messages.map(bytes=>decodeMessageFields(new Uint8Array(bytes)).video);
        if(frames.some(frame=>!frame||frame.format!==fixture.format))throw new Error('wire format mismatch');
        const config=videoConfig(frames[0].data,fixture.format);
        if(!config||config.width!==fixture.width||config.height!==fixture.height)throw new Error('sequence header geometry mismatch');
        result.config=config;
        if(acceleration==='recovery'){
          state={decoderGeneration:(state?.decoderGeneration||0)+1,stream:null,submitted:new Map(),stats:{frames:0}};
          window[document.documentElement.dataset.productId + '-desk-diagnostics']={};
          // Replay the synthetic keyframe sequence after the actual error callback.
          // Production recovery requests a fresh keyframe from the shared encoder.
          for(let attempt=0;attempt<2;attempt++){
            decoder=ensureDecoder(fixture.width,fixture.height,frames[0].data,fixture.format);
            if(!decoder)throw new Error('production decoder unavailable');
            const supported=await VideoDecoder.isConfigSupported({codec:config.codec});
            result.supported=supported.supported;
            if(!result.supported){resetDecoder();break;}
            try{
              for(const frame of frames)decoder.decode(new EncodedVideoChunk({type:frame.key?'key':'delta',timestamp:frame.pts*1000,data:frame.data}));
              await decoder.flush();break;
            }catch(error){
              if(attempt||!state.softwareDecoderCodecs?.[config.codec])throw error;
            }
          }
          result.decoded=state.stats.frames;
          result.softwareFallback=!!state.softwareDecoderCodecs?.[config.codec];
          if(result.supported&&result.decoded!==frames.length)throw new Error('production recovery picture count mismatch');
          results.push(result);continue;
        }
        const options={codec:config.codec,optimizeForLatency:true,hardwareAcceleration:acceleration};
        if(config.colorSpace)options.colorSpace=config.colorSpace;
        result.supported=(await VideoDecoder.isConfigSupported(options)).supported;
        if(!result.supported){results.push(result);continue;}
        let failure;const outputPts=[];
        const colorIndices=new Map(frames.map((frame,index)=>[frame.pts*1000,index]));
        const colorCanvas=fixture.colors?new OffscreenCanvas(1,1):null;
        const colorContext=colorCanvas?.getContext('2d',{willReadFrequently:true});
        if(fixture.colors)result.colors=[];
        decoder=new VideoDecoder({output:frame=>{
          if(frame.displayWidth!==fixture.width||frame.displayHeight!==fixture.height)failure='decoded geometry mismatch';
          if(fixture.colors){
            colorContext.drawImage(frame,32,32,1,1,0,0,1,1);
            const actual=[...colorContext.getImageData(0,0,1,1).data].slice(0,3);
            const expected=fixture.colors[colorIndices.get(frame.timestamp)];
            const maxError=expected?Math.max(...actual.map((value,i)=>Math.abs(value-expected[i]))):Infinity;
            result.colors.push({expected,actual,maxError});
            result.colorSpace??={matrix:frame.colorSpace.matrix,fullRange:frame.colorSpace.fullRange,
              primaries:frame.colorSpace.primaries,transfer:frame.colorSpace.transfer};
            if(maxError>fixture.colorTolerance)failure='decoded synthetic color mismatch';
          }
          outputPts.push(frame.timestamp);result.decoded++;frame.close();
        },error:e=>{failure=e.message;}});
        decoder.configure(options);
        for(const frame of frames)decoder.decode(new EncodedVideoChunk({type:frame.key?'key':'delta',timestamp:frame.pts*1000,data:frame.data}));
        await decoder.flush();
        if(failure)throw new Error(failure);
        if(result.decoded!==frames.length)throw new Error('decoded picture count mismatch');
        const expected=frames.map(frame=>frame.pts*1000).sort((a,b)=>a-b);
        if(JSON.stringify(outputPts.sort((a,b)=>a-b))!==JSON.stringify(expected))throw new Error('decoded timestamp mismatch');
      }catch(e){result.error=e.message;}
      finally{if(decoder&&decoder.state!=='closed')decoder.close();}
      results.push(result);
    }
    return results;
  },{fixtures,acceleration});
  await writeFile(output,JSON.stringify({scope:'synthetic native encoder -> production browser parser -> WebCodecs',acceleration,results},null,2)+'\n','utf8');
  console.log(JSON.stringify(results));
  if(results.some(result=>result.error))process.exitCode=1;
}finally{await browser.close();}
