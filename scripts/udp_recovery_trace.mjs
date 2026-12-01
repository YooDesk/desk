// Test-only bounded numeric outcome history; no packet contents or endpoint identity.
const DIRECTIONS=['toBrowser','toNative'];
const OUTCOMES=['received','rejected','randomDropped','forcedDropped','queueDropped',
  'sendCalled','sendOk','sendError','sendThrow'];
const BUCKET_MS=100,MAX_BUCKETS=128,MAX_SIZES=8,MAX_TRACES=16;
let admitted=0;
const counters=()=>Object.fromEntries(OUTCOMES.map(name=>[name,0]));

export function createUdpRecoveryTrace({enabled=false,now=()=>performance.now(),utc=()=>Date.now()}={}){
  if(!enabled||admitted>=MAX_TRACES)return {record(){},snapshot(){return null;}};
  admitted++;
  const rows=[];
  let origin,buckets=0,events=0;
  return {
    record(direction,outcome,bytes){
      if(!DIRECTIONS.includes(direction)||!OUTCOMES.includes(outcome)||
        !Number.isSafeInteger(bytes)||bytes<0||bytes>65535)return;
      const at=now();origin??=at;
      const index=Math.floor(Math.max(0,at-origin)/BUCKET_MS),timestamp=utc();
      let row=rows.at(-1);
      if(!row||row.index!==index){
        if(rows.length===MAX_BUCKETS)rows.shift();
        row={index,firstUtcMs:timestamp,lastUtcMs:timestamp,directions:{}};
        rows.push(row);buckets++;
      }
      row.lastUtcMs=timestamp;events++;
      const d=row.directions[direction]??={counts:counters(),sizes:[],sizeOverflowEvents:0};
      d.counts[outcome]++;
      let size=d.sizes.find(size=>size.bytes===bytes);
      if(!size&&d.sizes.length<MAX_SIZES){size={bytes,...counters()};d.sizes.push(size);}
      if(size)size[outcome]++;else d.sizeOverflowEvents++;
    },
    snapshot(){return {v:1,bucketMs:BUCKET_MS,maxBuckets:MAX_BUCKETS,maxSizesPerDirection:MAX_SIZES,
      maxTraces:MAX_TRACES,events,buckets,evictedBuckets:buckets-rows.length,
      rows:structuredClone(rows)};},
  };
}
