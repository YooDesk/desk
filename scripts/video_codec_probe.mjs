// Synthetic WebCodecs encode -> production header parser -> decode probe.
// This does not establish native encoder compatibility or desktop performance.
import {readFile,writeFile} from 'node:fs/promises';
import {chromium} from '../../gateway/frontend/node_modules/playwright/index.mjs';

const output=process.argv[2];
if(!output)throw new Error('output JSON path required');
const source=await readFile(new URL('../browser_static/app.js',import.meta.url),'utf8');
const start=source.indexOf('  function videoBits('),end=source.indexOf('  // 输出间隔',start);
if(start<0||end<=start)throw new Error('header parser boundary missing');
const browser=await chromium.launch({channel:'msedge',headless:true});
try{
  const page=await browser.newPage();
  await page.route('https://codec-probe.invalid/**',route=>route.fulfill({contentType:'text/html',body:'<!doctype html><title>Synthetic codec probe</title>'}));
  await page.goto('https://codec-probe.invalid/');
  await page.addScriptTag({content:source.slice(start,end)});
  const results=await page.evaluate(async()=>{
    const results=[];
    for(const [format,codec] of [['hevc','hev1.1.6.L120.B0'],['av1','av01.0.08M.08']]){
      const result={format,encoderSupported:false,decoderSupported:false,encoded:0,decoded:0};
      let encoder,decoder;
      try{
        const config={codec,width:320,height:180,bitrate:200000,framerate:30,latencyMode:'realtime',hardwareAcceleration:'prefer-software'};
        result.encoderSupported=(await VideoEncoder.isConfigSupported(config)).supported;
        if(!result.encoderSupported){results.push(result);continue;}
        const chunks=[];let failure;
        encoder=new VideoEncoder({output:chunk=>chunks.push(chunk),error:e=>{failure=e.message;}});
        encoder.configure(config);
        const canvas=new OffscreenCanvas(320,180),context=canvas.getContext('2d');
        for(let i=0;i<4;i++){
          context.fillStyle=`rgb(${i*40},80,120)`;context.fillRect(0,0,320,180);
          const frame=new VideoFrame(canvas,{timestamp:i*33333});
          try{encoder.encode(frame,{keyFrame:i===0});}finally{frame.close();}
        }
        await encoder.flush();if(failure)throw new Error(failure);
        result.encoded=chunks.length;
        if(!chunks.length)throw new Error('no encoded output');
        const bytes=new Uint8Array(chunks[0].byteLength);chunks[0].copyTo(bytes);
        const parsed=videoConfig(bytes,format);
        if(!parsed)throw new Error('production parser rejected actual sequence header');
        result.parsed=parsed;
        if(parsed.width!==320||parsed.height!==180)throw new Error('incorrect parsed geometry');
        const decodeConfig={codec:parsed.codec,optimizeForLatency:true};
        result.decoderSupported=(await VideoDecoder.isConfigSupported(decodeConfig)).supported;
        if(!result.decoderSupported)throw new Error('parsed decoder configuration unsupported');
        decoder=new VideoDecoder({output:frame=>{result.decoded++;frame.close();},error:e=>{failure=e.message;}});
        decoder.configure(decodeConfig);
        for(const chunk of chunks)decoder.decode(chunk);
        await decoder.flush();if(failure)throw new Error(failure);
        if(result.decoded!==4)throw new Error('decoded picture count differs');
      }catch(e){result.error=e.message;}
      finally{if(encoder&&encoder.state!=='closed')encoder.close();if(decoder&&decoder.state!=='closed')decoder.close();}
      results.push(result);
    }
    return results;
  });
  await writeFile(output,JSON.stringify({scope:'synthetic browser codecs only',results},null,2)+'\n','utf8');
  console.log(JSON.stringify(results));
  if(results.some(result=>result.error))process.exitCode=1;
}finally{await browser.close();}
