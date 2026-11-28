import {createRequire} from 'node:module';
import {fileURLToPath} from 'node:url';
import {existsSync,statSync,readFileSync} from 'node:fs';
import {createHash} from 'node:crypto';
import {execFileSync} from 'node:child_process';
import assert from 'node:assert/strict';

let clockInfo;
export function enableUdpClock(){
  if(process.platform!=='win32')return {kind:'platform-default'};
  if(clockInfo)return clockInfo;
  const addon=fileURLToPath(new URL('../artifacts/media-p3/udp_clock.node',import.meta.url));
  const source=new URL('./windows_udp_clock.cc',import.meta.url),build=new URL('./build_udp_clock.cmd',import.meta.url);
  if(!existsSync(addon)||statSync(source).mtimeMs>statSync(addon).mtimeMs||statSync(build).mtimeMs>statSync(addon).mtimeMs)
    execFileSync('cmd.exe',['/c','scripts\\build_udp_clock.cmd'],{
    cwd:fileURLToPath(new URL('..',import.meta.url)),windowsHide:true,stdio:'pipe'});
  const clock=createRequire(import.meta.url)(addon);
  assert.equal(clock.enabled,true,'test-process high resolution timer request failed');
  clockInfo={kind:'winmm-1ms-process-request',honorsTimerRequest:clock.honorsTimerRequest,
    addonSha256:createHash('sha256').update(readFileSync(addon)).digest('hex')};
  return clockInfo;
}
