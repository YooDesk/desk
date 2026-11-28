// 真实 Edge/Native 的 DCEP、字节载体兼容与分片互通，不是生产授权或视频 FPS 验收。
import {spawn} from 'node:child_process';
import {createInterface} from 'node:readline';
import {readFile, mkdir, writeFile} from 'node:fs/promises';
import {resolve, dirname} from 'node:path';
import {chromium} from '../../gateway/frontend/node_modules/playwright/index.mjs';

const binary = process.argv[2];
const output = process.argv[3];
if (!binary || !output) throw new Error('native probe binary and output JSON required');
const wire = await readFile(new URL('../frontend/packages/transport/media-wire.js', import.meta.url), 'utf8');
const receiver = await readFile(new URL('../frontend/packages/transport/media-receiver.js', import.meta.url), 'utf8');
const mediaPeerSource = await readFile(new URL('../frontend/packages/transport/media-peer.js', import.meta.url), 'utf8');
const source = (wire + '\n' + receiver.replace(/^import .*;\r?\n/gm, '') + '\n' +
  mediaPeerSource.replace(/^import .*;\r?\n/gm, '')).replace(/^export /gm, '');
const report = {v: 1, scope: 'DCEP and opaque synthetic messages, not authorization or desktop FPS', cases: []};
const browser = await chromium.launch({channel: 'msedge', headless: true,
  args: ['--disable-features=WebRtcHideLocalIpsWithMdns']});

try {
  for (const [legacyNative, requested, production = false, profile = 'legacy200'] of [[true, true], [false, false], [false, true], [false, true, true], [false, true, true, 'recovery400']]) {
    const child = spawn(resolve(binary), legacyNative ? ['--legacy'] : production ? ['--production-bridge'] : [], {stdio: ['pipe', 'pipe', 'pipe'], windowsHide: true});
    const lines = createInterface({input: child.stdout});
    let signalChain = Promise.resolve();
    const pending = [];
    const page = await browser.newPage();
    let stderr = '';
    child.stderr.on('data', (data) => {stderr = (stderr + data).slice(-4096);});
    const send = (message) => { if (child.stdin.writable) child.stdin.write(JSON.stringify(message) + '\n'); };
    lines.on('line', (line) => {
      const value = JSON.parse(line);
      if (value.type === 'answer' || value.type === 'candidate') {
        signalChain = signalChain.then(async () => {
          pending.push(value);
          await page.evaluate(() => window.probeReady);
          while (pending.length) await page.evaluate((value) => window.signal(value), pending.shift());
        });
      }
    });
    try {
      await page.exposeFunction('nativeSignal', send);
      await page.addScriptTag({content: source});
      await page.evaluate(async ({requested, production, profile}) => {
        const pc = window.pc = new RTCPeerConnection({iceServers: []});
        const productionPeer = production ? new MediaPeer(pc, {profile}) : null;
        window.result = {mainEcho: false, media: [], reliableControl: 0, reliableText: 0, gaps: 0, remoteChannels: [], failure: null};
        let remoteSet = false;
        const candidates = [];
        window.signal = async (message) => {
          if (message.type === 'answer') {
            await pc.setRemoteDescription({type: 'answer', sdp: message.sdp});
            remoteSet = true;
            for (const candidate of candidates.splice(0)) await pc.addIceCandidate(candidate);
          } else if (!remoteSet) candidates.push(message.candidate);
          else await pc.addIceCandidate(message.candidate);
        };
        window.probeReady = true;
        const mediaChannels = new Map();
        let cap, hello, ready, bound = false;
        const productionListener = {
          onBound() {bound = true;},
          onGap() {window.result.gaps++;},
          onFailure() {window.result.failure = 'production browser media failed';},
          onMessage(frame) {
            const expected = frame.message === 1n ? 32771 : 40003;
            if (frame.bytes.length !== expected || !frame.bytes.every((v,i) => v === i * 31 % 251)) {
              window.result.failure = 'production browser opaque bytes differ'; return;
            }
            window.result.media.push(frame.message.toString());
          },
        };
        const assembled = new MediaReceiver({flow: 1, onGap() {window.result.gaps++;}, onMessage(frame) {
          const expected = frame.message === 1n ? 32771 : 40003;
          const decoded = decodeMediaWsFrame(frame.bytes);
          if (decoded.epoch !== frame.epoch || decoded.flags !== frame.flags ||
              decoded.data.length !== expected || !decoded.data.every((v, i) => v === i * 31 % 251)) {
            window.result.failure = 'opaque message bytes differ'; return;
          }
          window.result.media.push(frame.message.toString());
        }});
        const bind = () => {
          if (production) {
            if (!bound && ready && productionPeer.available) productionPeer.attach(ready, productionListener);
            return;
          }
          if (bound || !hello || !cap || mediaChannels.size !== 2 ||
              (production && !ready) ||
              [...mediaChannels.values()].some((channel) => channel.readyState !== 'open')) return;
          bound = true;
          cap.send(encodeMediaControl({kind: 'bind', v: 1, peer: hello.peer, flow: 1, nonce: production ? ready.nonce : '00000000000000000000000000000002'}));
        };
        pc.ondatachannel = ({channel}) => {
          window.result.remoteChannels.push(channel.label);
          if (!requested) {window.result.failure = 'unexpected native-created channel'; return;}
          if (production) {
            if (channel.label === MEDIA_CAP_PROTOCOL + mediaProfile(profile).suffix) channel.addEventListener('message', bind);
            return;
          }
          channel.binaryType = 'arraybuffer';
          if (channel.label === MEDIA_CAP_PROTOCOL) {
            if (!channel.ordered || channel.maxRetransmits !== null || channel.maxPacketLifeTime !== null)
              throw new Error('wrong capability reliability');
            cap = channel;
            channel.onmessage = ({data}) => {
              const control = decodeMediaControl(data);
              if (control.kind === 'hello') {hello = control; bind();}
              else if (control.kind === 'frame' && hello && control.peer === hello.peer) {
                assembled.announce({...control, message: BigInt(control.message)});
              } else window.result.failure = 'unexpected capability control';
            };
          } else {
            const critical = channel.label === 'raccess.media-critical.v1:1';
            if (channel.ordered || channel.maxRetransmits !== null || (critical ? channel.maxPacketLifeTime !== null : channel.maxPacketLifeTime !== 200)) {
              window.result.failure = 'wrong media reliability'; return;
            }
            mediaChannels.set(channel.label, channel);
            channel.onmessage = ({data}) => {
              try {assembled.push(new Uint8Array(data), critical);} catch {window.result.failure = 'media frame rejected';}
            };
            channel.onopen = bind;
          }
          bind();
        };
        const main = pc.createDataChannel('raccess.data.v2', {ordered: true, protocol: 'raccess.data.v2' + (requested ? mediaProfile(profile).request : '')});
        main.binaryType = 'arraybuffer';
        main.onopen = () => main.send(new TextEncoder().encode('TEST'));
        let reliable = new Uint8Array();
        main.onmessage = ({data}) => {
          const joined = new Uint8Array(reliable.length + data.byteLength);
          joined.set(reliable); joined.set(new Uint8Array(data), reliable.length); reliable = joined;
          if (!window.result.mainEcho && reliable.length >= 4) {
            window.result.mainEcho = new TextDecoder().decode(reliable.subarray(0, 4)) === 'OKAY';
            reliable = reliable.subarray(4);
          }
          if (!production) return;
          while (reliable.length >= 2) {
          const header = reliable[1] === 126 ? 4 : 2;
          if (reliable.length < header) return;
          const size = header === 4 ? new DataView(reliable.buffer, reliable.byteOffset).getUint16(2) : reliable[1];
          if (![0x81, 0x82].includes(reliable[0]) || size > 1024) {window.result.failure = 'production reliable WS invalid'; return;}
          if (reliable.length < header + size) return;
          if (reliable[0] === 0x81) {
            const text = new TextDecoder().decode(reliable.subarray(header, header + size));
            if (!ready) {
              ready = decodeMediaControl(text);
              if (ready.kind !== 'ready' || (hello && ready.peer !== hello.peer)) {window.result.failure = 'production binding invalid'; return;}
            } else {
              const control = JSON.parse(text);
              if (control.type !== 'pong' || control.id !== 42) {window.result.failure = 'production reliable text differs'; return;}
              window.result.reliableText++;
            }
          } else {
            const control = decodeMediaWsFrame(reliable.subarray(0, header + size));
            if (control.flags !== 4 || control.data.join(',') !== '9,8,7') {window.result.failure = 'production reliable control differs'; return;}
            window.result.reliableControl++;
          }
          reliable = reliable.subarray(header + size);
          bind();
          }
        };
        await pc.setLocalDescription(await pc.createOffer());
        if (pc.iceGatheringState !== 'complete') await new Promise((resolve) => {
          pc.addEventListener('icegatheringstatechange', () => {if (pc.iceGatheringState === 'complete') resolve();});
        });
        await window.nativeSignal({type: 'offer', sdp: pc.localDescription.sdp});
      }, {requested, production, profile});
      await page.waitForFunction(() => window.result.mainEcho || window.result.failure, null, {timeout: 15000});
      if (!legacyNative && requested) await page.waitForFunction((production) =>
        (window.result.media.length === 2 && (!production || (window.result.reliableControl === 1 && window.result.reliableText === 1))) || window.result.failure,
        production, {timeout: 10000});
      else await page.waitForTimeout(200);
      await signalChain;
      const result = await page.evaluate(() => window.result);
      if (result.failure || !result.mainEcho || result.gaps ||
          ((!legacyNative && requested) ? result.media.join(',') !== '1,2' : result.remoteChannels.length !== 0)) {
        throw new Error('media capability compatibility failed: ' + JSON.stringify(result));
      }
      report.cases.push({legacyNative, requested, production, profile, ...result});
      // 先通知 fixture 正常退出；避免 PC 主动关闭被当成探针失败。
      send({type: 'stop'});
      const closed = await new Promise((resolve) => {
        child.once('exit', (code) => resolve(code));
        setTimeout(() => {child.kill(); resolve(-1);}, 5000).unref();
      });
      if (closed !== 0) throw new Error('native probe did not stop cleanly: ' + stderr);
    } finally {
      lines.close();
      if (child.exitCode === null) child.kill();
      await page.close();
    }
  }
  report.passed = true;
} catch (error) {
  report.passed = false;
  report.error = error.message;
  throw error;
} finally {
  await browser.close();
  await mkdir(dirname(resolve(output)), {recursive: true});
  await writeFile(output, JSON.stringify(report, null, 2));
  console.log(JSON.stringify({passed: report.passed, cases: report.cases.length, scope: report.scope}));
}
