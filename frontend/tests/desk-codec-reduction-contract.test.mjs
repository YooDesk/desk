import test from 'node:test';
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {existsSync} from 'node:fs';
import Ajv2020 from 'ajv/dist/2020.js';

const vectors=JSON.parse(await readFile(new URL('../../protocol/vectors-v2/desk-video-codec-reduction.json',import.meta.url),'utf8'));
// Always validate this checkout; validate sibling snapshots when the group workspace is present.
const repositories=['desk','gateway','webservice','vnc','rdp','ssh'].filter(repo=>
  repo==='desk'||existsSync(new URL(`../../../${repo}/AGENTS.md`,import.meta.url)));
for(const repo of repositories){
  const schema=JSON.parse(await readFile(new URL(`../../../${repo}/protocol/desk-endpoint-v2.schema.json`,import.meta.url),'utf8'));
  const validate=new Ajv2020({strict:true}).compile(schema);
  test(`${repo} codec reduction request contract uses strict synchronized fields`,()=>{
    for(const item of vectors.cases)assert.equal(validate(item.request),item.schema_valid,JSON.stringify(item.request));
  });
}
