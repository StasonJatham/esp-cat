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
  const webp = Buffer.from(source.match(/image\/webp;base64,([^"]+)"/)[1],"base64");
  assert.equal(webp.toString("ascii",8,16),"WEBPVP8L");
  assert.equal(webp[20],0x2f);
  const dimensions = webp.readUInt32LE(21);
  assert.equal((dimensions & 0x3fff)+1,384);
  const height = ((dimensions >>> 14) & 0x3fff)+1;
  assert.equal(height%46,0);
  const catalog = readFileSync("esp-cat-display/src/pet/catalog.rs","utf8").split("register! {")[1].split("}")[0];
  const base = [...catalog.matchAll(/^\s*(\w+):/gm)].map(match=>match[1]);
  const presets = JSON.parse(readFileSync("esp-cat-display/cat/animations.v2.json","utf8")).animations;
  assert.deepEqual(Object.keys(clips).sort(),[...base,...Object.keys(presets)].sort());
  const count = height/46*8;
  for (const [name,[rest,pause,tracks,enter=[],weights]] of Object.entries(clips)) {
    assert.ok(rest>=0 && rest<count && tracks.length && pause>=0,name);
    if (weights) {
      assert.equal(weights.length,tracks.length);
      assert.equal(weights.reduce((a,b)=>a+b),600);
    } else {
      assert.equal(tracks[0].reduce((sum,step)=>sum+step[1],0),presets[name].default_duration_ms);
    }
    const frames = tracks.flat();
    assert.ok(new Set(frames.map(step=>step[0])).size>1,name);
    for(const [frame,ms] of [...frames,...enter]) assert.ok(frame>=0 && frame<count && ms>0,name);
    assert.equal(play({},name),name);
    assert.equal(play({animation:name}),name);
    assert.equal(play({animation:name,meeting:"on"}),"Meeting");
  }
  assert.equal(registry.get("esp-cat-card").getStubConfig().show_state,false);
  assert.doesNotMatch(source,/<footer|<header|<ha-icon|<bdi/);
  assert.equal(play({animation:"unknown"},"Coffee"),"Coffee");
  assert.equal(play({animation:"__proto__"},"Coffee"),"Coffee");
  assert.ok(source.length<100000);
});

test("meeting overrides all signals and manual poses",()=>{
  for (const scene of Object.keys(scenes)) {
    assert.equal(play({meeting:"on",guard:"on",door:"on",visitor:"on",internet:"off"},scene),"Meeting");
  }
  assert.equal(play({presence:"off"}),"Guard");
  assert.equal(play({guard:"on",animation:"Coffee"}),"Coffee");
  assert.equal(play({guard:"on",animation:"unknown"}),"Guard");
  assert.equal(play({guard:"on",meeting:"on",animation:"Coffee"}),"Meeting");
  assert.equal(play({presence:"off"},"Coffee"),"Coffee");
  assert.equal(play({door:"on",animation:"Coffee"}),"Coffee");
  assert.equal(play({presence:"unavailable",internet:"unknown"},"Coffee"),"Coffee");
  assert.equal(play({visitor:"on",guard:"on"}),"Visitor");
  assert.equal(play({door:"on",guard:"on"}),"Door");
});

test("night work requires presence and respects overrides",()=>{
  for (const at of ["21:00", "00:00", "05:59"]) {
    assert.equal(play({presence:"on"},"auto",at),"NightWork");
    assert.equal(play({presence:"present"},"auto",at),"NightWork");
    assert.equal(play({presence:"unknown"},"auto",at),"Sleep");
    assert.equal(play({presence:"on",meeting:"on"},"auto",at),"Meeting");
    assert.equal(play({presence:"on",guard:"on"},"auto",at),"Guard");
  }
});

test("local clock, lunch boundaries and occasional weather",()=>{
  for (const [time,scene] of [["05:59","Sleep"],["07:00","Morning"],["11:59","Work"],["12:00","Lunch"],["12:29","Lunch"],["12:30","Work"],["21:00","Sleep"]]) {
    assert.equal(play({},"auto",time),scene);
  }
  assert.equal(play({weather:"cloudy"},"auto","15:00"),"Overcast");
  assert.equal(play({weather:"rainy"},"auto","15:00"),"Rain");
  assert.equal(play({weather:"rainy"},"auto","15:01"),"Work");
});

test("ignore stale weather attributes",()=>{
  for (const state of ["unknown","unavailable","sunny"]) {
    const hass={config:{time_zone:"Europe/Berlin"}, states:{sky:{state,attributes:{temperature:35}}}};
    assert.equal(choose({scene:"auto",weather:"sky"},hass,new Date("2026-03-01T15:00:00+01:00")),state==="sunny"?"Heat":"Work");
  }
});
