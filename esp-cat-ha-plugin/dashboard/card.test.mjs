import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import vm from "node:vm";

const source = readFileSync(".tools/releases/esp-cat-card.js", "utf8");
const registry = new Map();
const context = vm.createContext({
  Image: class {},
  HTMLElement: class {},
  customElements: { get: key=>registry.get(key), define: (key,value)=>registry.set(key,value) },
  window: {}
});
const {choose,clips,scenes} = vm.runInContext(source+"\n;({choose,clips,scenes})",context);
const play = (states, scene="auto", at="12:00") => choose(
  {scene,...Object.fromEntries(Object.keys(states).map(k=>[k,k]))},
  {config:{time_zone:"Europe/Berlin"},states:Object.fromEntries(Object.entries(states).map(([k,state])=>[k,{state}]))},
  new Date("2026-03-01T"+at+":00+01:00")
);

test("standalone picker and generated tracks",()=>{
  assert.equal(context.window.customCards[0].type,"esp-cat-card");
  assert.ok(registry.has("esp-cat-card-editor"));
  assert.deepEqual(Object.keys(clips).sort(),Object.keys(scenes).filter(k=>k!=="auto").sort());
  const png = Buffer.from(source.match(/base64,([^"]+)"/)[1],"base64");
  assert.equal(png.readUInt32BE(16),384);
  const items = Object.values(clips);
  for (const [i,[start,pause,tracks]] of items.entries()) {
    const end = items[i+1]?.[0] ?? (png.readUInt32BE(20)/40*8);
    assert.ok(tracks.length && pause>0);
    for(const [frame,ms] of tracks.flat()) assert.ok(frame>=0 && start+frame<end && ms>0);
  }
  assert.ok(source.length<100000);
});

test("meeting overrides all signals and manual poses",()=>{
  for (const scene of Object.keys(scenes)) {
    assert.equal(play({meeting:"on",guard:"on",door:"on",visitor:"on",internet:"off"},scene),"Meeting");
  }
  assert.equal(play({presence:"off"}),"Guard");
  assert.equal(play({presence:"unavailable",internet:"unknown"},"Coffee"),"Coffee");
  assert.equal(play({visitor:"on",guard:"on"}),"Visitor");
  assert.equal(play({door:"on",guard:"on"}),"Door");
});

test("local clock, lunch boundaries and occasional weather",()=>{
  for (const [time,scene] of [["05:59","Sleep"],["07:00","Morning"],["11:59","Work"],["12:00","Lunch"],["12:29","Lunch"],["12:30","Work"],["21:00","Sleep"]]) {
    assert.equal(play({},"auto",time),scene);
  }
  assert.equal(play({weather:"rainy"},"auto","15:00"),"Rain");
  assert.equal(play({weather:"rainy"},"auto","15:01"),"Work");
});
