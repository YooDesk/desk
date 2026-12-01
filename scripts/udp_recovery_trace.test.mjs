import test from 'node:test';
import assert from 'node:assert/strict';
import {createUdpRecoveryTrace} from './udp_recovery_trace.mjs';

test('dense bursts retain bounded time coverage and exact sparse retry sizes',()=>{
  let at=0;
  const trace=createUdpRecoveryTrace({enabled:true,now:()=>at,utc:()=>1000000+at});
  for(let bucket=0;bucket<5000;bucket++){
    at=bucket*100;
    for(let i=0;i<100;i++)trace.record('toBrowser','received',1225);
    trace.record('toBrowser','randomDropped',1225);
  }
  const result=trace.snapshot();
  assert.equal(result.rows.length,128);assert.equal(result.buckets,5000);
  assert.equal(result.evictedBuckets,4872);assert.equal(result.events,505000);
  assert.equal(result.rows[0].firstUtcMs,1487200);
  assert.equal(result.rows.at(-1).lastUtcMs-result.rows[0].firstUtcMs,12700);
  assert(result.rows.every(row=>row.directions.toBrowser.sizes[0].received===100&&
    row.directions.toBrowser.sizes[0].randomDropped===1));
});

test('size overflow is explicit and snapshots do not mutate recorded totals',()=>{
  const trace=createUdpRecoveryTrace({enabled:true,now:()=>0,utc:()=>100});
  for(let size=1;size<=20;size++)trace.record('toNative','sendOk',size);
  trace.record('toBrowser','sendError',1225);
  const first=trace.snapshot(),d=first.rows[0].directions.toNative;
  assert.equal(d.sizes.length,8);assert.equal(d.counts.sendOk,20);assert.equal(d.sizeOverflowEvents,12);
  d.counts.sendOk=999;
  assert.equal(trace.snapshot().rows[0].directions.toNative.counts.sendOk,20);
  assert.equal(trace.snapshot().rows[0].directions.toBrowser.counts.sendError,1);
});

test('disabled recording avoids clocks and invalid fields never enter history',()=>{
  const disabled=createUdpRecoveryTrace({now:()=>{throw new Error('unexpected clock');}});
  disabled.record('toBrowser','received',1);assert.equal(disabled.snapshot(),null);
  const trace=createUdpRecoveryTrace({enabled:true});
  trace.record('private-address','received',1);trace.record('toBrowser','private-payload',1);
  trace.record('toBrowser','received','private-content');trace.record('toBrowser','received',65536);
  assert.equal(trace.snapshot().events,0);assert(!JSON.stringify(trace.snapshot()).includes('private'));
});
