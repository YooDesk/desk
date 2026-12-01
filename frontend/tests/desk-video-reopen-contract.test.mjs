import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {existsSync} from 'node:fs';
import test from 'node:test';
import vm from 'node:vm';
import Ajv2020 from 'ajv/dist/2020.js';

const vectors=JSON.parse(await readFile(new URL('../../protocol/vectors-v2/desk-video-reopen.json',import.meta.url),'utf8'));
const source=await readFile(new URL('../../browser_static/app.js',import.meta.url),'utf8');
const start=source.indexOf('  function videoReopenSupported('),end=source.indexOf('  function applyCapabilities(',start);
assert(start>=0&&end>start);
const scope=vm.createContext({});vm.runInContext(source.slice(start,end),scope);
for(const item of vectors.cases)test('video re-subscription capability: '+item.name,()=>{
  assert.equal(scope.videoReopenSupported({supported_features:item.features}),item.supported);
});
// Always validate this checkout; validate sibling snapshots when the group workspace is present.
const repositories=['desk','gateway','webservice','vnc','rdp','ssh'].filter(repo=>
  repo==='desk'||existsSync(new URL(`../../../${repo}/AGENTS.md`,import.meta.url)));
for(const repo of repositories){
  const schema=JSON.parse(await readFile(new URL(`../../../${repo}/protocol/business-v2.schema.json`,import.meta.url),'utf8'));
  const response=(schema.$defs||schema.definitions).CapabilitiesResponse;
  const validate=new Ajv2020({strict:true}).compile(response.properties.data.properties.supported_features);
  test(`${repo} existing v2 feature list accepts the additive capability without schema relaxation`,()=>{
    for(const item of vectors.cases)assert.equal(validate(item.features),item.schema_valid,item.name);
  });
}
test('available sibling protocol snapshots share the same capability vectors and compatibility decision',async()=>{
  for(const file of ['vectors-v2/desk-video-reopen.json','desk-video-reopen-v2.md']){
    const expected=await readFile(new URL('../../protocol/'+file,import.meta.url),'utf8');
    for(const repo of ['gateway','webservice','vnc','rdp','ssh','connector'].filter(repo=>
      existsSync(new URL(`../../../${repo}/AGENTS.md`,import.meta.url))))
      assert.equal(await readFile(new URL(`../../../${repo}/protocol/${file}`,import.meta.url),'utf8'),expected);
  }
});
