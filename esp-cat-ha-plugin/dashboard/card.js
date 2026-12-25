const scenes = {
  auto: ["Automatic", "Automatisch"],
  Morning: ["Waking up", "Aufwachen"],
  Work: ["Working", "Arbeitet"],
  Coffee: ["Coffee", "Kaffeepause"],
  Yawn: ["Yawning", "Gähnt"],
  Lunch: ["Lunch", "Mittagspause"],
  Sleep: ["Sleeping", "Schläft"],
  NightWork: ["Sleepy typing", "Müde am Laptop"],
  Meeting: ["Meeting", "Meeting"],
  Cold: ["Cold", "Friert"],
  Door: ["Door open", "Tür offen"],
  Gain: ["Gains", "Kursplus"],
  Loss: ["Losses", "Kursverlust"],
  Hearts: ["Happy", "Glücklich"],
  Chase: ["Chasing", "Spielt"],
  Guard: ["Guarding", "Wacht"],
  Petting: ["Purring", "Schnurrt"],
  Rain: ["Rain", "Regen"],
  Heat: ["Hot", "Hitze"],
  Box: ["Parcel", "Paket"],
  Christmas: ["Christmas", "Weihnachten"],
  Break: ["Break", "Pause"],
  Espresso: ["Espresso", "Espresso"],
  Latte: ["Latte", "Latte"],
  ReactIdle: ["Resting", "Ruht"],
  ReactHappy: ["Cheerful", "Fröhlich"],
  ReactCurious: ["Curious", "Neugierig"],
  ReactLoved: ["Loved", "Verliebt"],
  ReactSurprised: ["Surprised", "Überrascht"],
  ReactSad: ["Sad", "Traurig"],
  ReactSleepy: ["Sleepy", "Müde"],
  ReactEat: ["Eating", "Frisst"],
  ReactDrink: ["Drinking", "Trinkt"],
  ReactWave: ["Waving", "Winkt"],
  ReactDance: ["Dancing", "Tanzt"],
  ReactJump: ["Jumping", "Springt"],
  ReactShiver: ["Shivering", "Zittert"],
  ReactAngry: ["Angry", "Wütend"],
  ReactChristmas: ["Festive", "Festlich"],
  LookCap: ["Cap", "Kappe"],
  LookBeanie: ["Beanie", "Mütze"],
  LookCrown: ["Crown", "Krone"],
  LookParty: ["Party", "Party"],
  LookHeadset: ["Headset", "Headset"],
  LookFish: ["Fish", "Fisch"],
  Snow: ["Snow", "Schnee"],
  Sun: ["Sunny", "Sonnig"],
  Overcast: ["Cloudy", "Bewölkt"],
  Warm: ["Warm", "Warm"],
  Fright: ["Fright", "Erschrocken"],
  HayFever: ["Hay fever", "Heuschnupfen"],
  Frost: ["Frost", "Frost"],
  LookStraw: ["Straw hat", "Strohhut"],
  LookPilot: ["Pilot", "Pilot"],
  LookSweetheart: ["Sweetheart", "Schatz"],
  LookMagic: ["Wizard", "Zauberer"],
  LookArtist: ["Artist", "Künstler"],
  LookPatisserie: ["Pastry chef", "Konditor"],
  ReactRelaxed: ["Relaxed", "Entspannt"],
  ReactBashful: ["Bashful", "Schüchtern"],
  ReactProud: ["Proud", "Stolz"],
  Bloom: ["Blossoms", "Blüten"],
  Crescent: ["Crescent", "Mondsichel"],
  Candle: ["Candlelight", "Kerzenschein"],
  Lotus: ["Lotus", "Lotus"],
  Lantern: ["Lantern", "Laterne"],
  Diya: ["Lights", "Lichterfest"],
  Harvest: ["Harvest", "Ernte"],
  Quiet: ["Quiet", "Stille"],
  Confetti: ["Confetti", "Konfetti"],
  Starry: ["Stars", "Sterne"],
  Evergreen: ["Evergreen", "Tannengrün"],
  Visitor: ["Visitor", "Besuch"],
  Doorbell: ["Doorbell", "Türklingel"],
  Disconnected: ["Offline", "Offline"],
  pilot: ["Flying", "Fliegt"],
  sweetheart: ["Smitten", "Verknallt"],
  magic: ["Magic", "Zaubert"],
  artist: ["Painting", "Malt"],
  patisserie: ["Baking", "Backt"],
  relaxed: ["Relaxing", "Entspannt"],
  bashful: ["Blushing", "Errötet"],
  proud: ["Proud", "Stolz"],
  idle: ["Idle", "Rastet"],
  happy: ["Delighted", "Erfreut"],
  dance: ["Dancing", "Tanzt"],
  crown_happy_dance: ["Royal dance", "Königstanz"],
  sleepy_espresso: ["Sleepy espresso", "Müder Espresso"],
  laptop: ["Typing", "Tippt"],
  meeting: ["Meeting", "Meeting"],
  sleeping: ["Asleep", "Schläft"],
  stock: ["Stocks", "Börse"],
  celebrate: ["Celebrating", "Feiert"],
  wave: ["Waving", "Winkt"],
  shiver: ["Shivering", "Zittert"],
  jump: ["Jumping", "Springt"],
  eat: ["Eating", "Frisst"],
  drink: ["Drinking", "Trinkt"],
  sad: ["Sad", "Traurig"],
  espresso: ["Espresso", "Espresso"],
  latte: ["Latte with milk moustache", "Latte mit Milchbart"],
};
const fields = {
  animation: ["Animation from sensor or helper", "Animation aus Sensor oder Helfer"],
  show_state: ["Show current state", "Aktuellen Zustand anzeigen"],
  scene: ["Default animation", "Standardanimation"],
  compact: ["Transparent background", "Transparenter Hintergrund"],
  meeting: ["Meeting · always takes priority", "Meeting · hat immer Vorrang"],
  guard: ["Guard mode", "Wachmodus"],
  presence: ["Room occupied · off activates guard", "Raum belegt · aus aktiviert Wachmodus"],
  visitor: ["Visitor at the door", "Besuch vor der Tür"],
  door: ["Open door", "Offene Tür"],
  internet: ["Internet connected", "Internet verbunden"],
  weather: ["Weather", "Wetter"],
};
const binary = ["meeting","guard","presence","visitor","door","internet"];
const language = hass => hass?.language?.startsWith("de") ? 1 : 0;
const entity = (name, domain, device_class) => ({name, selector:{entity:{domain, device_class}}});
const clock = new Map();
function localMinutes(zone, date) {
  if (!clock.has(zone)) {
    clock.set(zone, new Intl.DateTimeFormat("en-GB", {timeZone: zone, hour:"2-digit", minute:"2-digit", hourCycle:"h23"}));
  }
  const [hour, minute] = clock.get(zone).format(date).split(":").map(Number);
  return hour * 60 + minute;
}
const isMeeting = scene => scene === "Meeting" || scene === "meeting";
function choose(config, hass, date) {
  const state = key => hass?.states?.[config[key]]?.state;
  if (state("meeting") === "on" || config.scene === "Meeting") return "Meeting";
  const requested = state("animation");
  if (isMeeting(requested)) return requested;
  if (isMeeting(config.scene)) return config.scene;
  if (state("internet") === "off") return "Disconnected";
  if (state("visitor") === "on") return "Visitor";
  if (Object.hasOwn(clips, requested)) return requested;
  if (config.scene && config.scene !== "auto") return config.scene;
  if (state("door") === "on") return "Door";
  if (state("guard") === "on" || state("presence") === "off") return "Guard";
  const minute = localMinutes(hass?.config?.time_zone, date);
  if (minute < 360 || minute >= 1260) {
    return ["on", "present"].includes(state("presence")) ? "NightWork" : "Sleep";
  }
  if (minute < 540) return "Morning";
  if (minute >= 720 && minute < 750) return "Lunch";
  if (minute % 10 === 0) {
    const sky = state("weather");
    if (!sky || sky === "unknown" || sky === "unavailable") return "Work";
    if (["rainy", "pouring", "lightning-rainy"].includes(sky)) return "Rain";
    if (["snowy", "snowy-rainy"].includes(sky)) return "Snow";
    if (["cloudy","partlycloudy","fog"].includes(sky)) return "Overcast";
    const attrs = hass?.states?.[config.weather]?.attributes;
    const temp = attrs?.temperature;
    if (typeof temp === "number") {
      const c = attrs.temperature_unit === "°F" ? (temp-32)/1.8 : temp;
      if (c <= 0) return "Frost";
      if (c >= 30) return "Heat";
      if (c >= 23) return "Warm";
    }
    if (sky === "sunny") return "Sun";
  }
  return "Work";
}
class CatEditor extends HTMLElement {
  setConfig(config) {
    this.config = config;
    this.render();
  }
  set hass(value) {
    this.ha = value;
    this.render();
  }
  render() {
    if (!this.ha || !this.config) return;
    if (!this.form) {
      this.form = document.createElement("ha-form");
      this.form.addEventListener("value-changed", event => {
        this.config = {...event.detail.value, type: this.config.type};
        this.dispatchEvent(new CustomEvent("config-changed", {detail:{config:this.config}, bubbles:true, composed:true}));
      });
      this.append(this.form);
    }
    const l = language(this.ha);
    if (this.lang !== l) {
      this.lang = l;
      const group = (title, schema) => ({type:"expandable", name:"", title, schema});
      this.form.computeLabel = item => fields[item.name]?.[l] ?? item.title;
      this.form.schema = [
        {name:"show_state",selector:{boolean:{}}},
        {name:"scene", selector:{select:{mode:"dropdown",options:Object.entries(scenes).map(([value,label]) => ({value,label:value === "auto" ? label[l] : label[l]+" · "+value}))}}},
        {name:"compact", selector:{boolean:{}}},
        entity("animation",["sensor","input_select","input_text","select"]),
        entity("meeting",["input_boolean","binary_sensor","switch","calendar"]),
        group(l ? "Präsenz und Ereignisse" : "Presence and events",binary.slice(1).map(key => entity(key,["binary_sensor","input_boolean","switch"]))),
        entity("weather",["weather","sensor"])
      ];
    }
    this.form.hass = this.ha;
    this.form.data = this.config;
  }
}
const art = new Image();
art.src = atlas;
const style = `
  :host{display:block;height:100%}
  ha-card{height:100%;min-height:100px;display:flex;flex-direction:column;box-sizing:border-box;overflow:hidden}
  output{align-self:center;max-width:95%;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;margin:0 0 10px;font-size:13px;font-weight:500;line-height:22px;color:var(--primary-text-color)}
  ha-card[meeting] output{color:var(--error-color,#dc4343)}
  button{position:relative;display:grid;place-items:center;flex:1 1 140px;min-height:0;cursor:pointer;background:none;padding:0;margin:6px;border:0;border-radius:12px}
  button:focus-visible{outline:2px solid var(--primary-color)}
  canvas{position:absolute;height:100%;max-width:100%;object-fit:contain;image-rendering:pixelated}
  button:before{content:"";position:absolute;bottom:1%;width:min(54%,154px);height:7%;background:var(--primary-text-color);opacity:.07;border-radius:50%}
  [hidden]{display:none}
  ha-card[compact]{border:0;box-shadow:none;background:none;min-height:80px}
  ha-card[compact] button{flex-basis:120px}
  button:disabled{cursor:default}
`;
class EspCat extends HTMLElement {
  static getConfigElement() { return document.createElement("esp-cat-card-editor"); }
  static getStubConfig() { return {scene:"auto",compact:false,show_state:false}; }
  getCardSize() { return this.config?.show_state ? 4 : 3; }
  getGridOptions() { return {columns:6,rows:this.getCardSize(),min_columns:3,min_rows:this.config?.show_state ? 3 : 2}; }
  constructor() {
    super();
    const root = this.attachShadow({mode:"open"});
    root.innerHTML = `<style>${style}</style><ha-card>
      <button type="button"><canvas width="48" height="46"></canvas></button>
      <output hidden></output>
    </ha-card>`;
    this.card = root.querySelector("ha-card");
    this.button = root.querySelector("button");
    this.ctx = root.querySelector("canvas").getContext("2d");
    this.reduced = matchMedia("(prefers-reduced-motion: reduce)");
    this.observer = new IntersectionObserver(([entry]) => {
      this.visible = entry.isIntersecting;
      this.refresh();
    });
    this.button.onclick = () => {
      if (isMeeting(this.scene)) return;
      this.petUntil = Date.now()+2600;
      this.refresh();
    };
  }
  setConfig(config) {
    if (config.scene && !Object.hasOwn(scenes, config.scene)) throw new Error("Unknown ESP Cat animation");
    this.config = config;
    this.inputs = [...binary,"animation","weather"].map(key=>config[key]).filter(Boolean);
    this.refresh();
  }
  set hass(value) {
    const old = this.ha;
    this.ha = value;
    if (old && old.language === value.language && old.locale === value.locale &&
        old.config === value.config && this.inputs?.every(key => old.states[key] === value.states[key])) return;
    this.refresh();
  }
  connectedCallback() {
    this.observer.observe(this);
    document.addEventListener("visibilitychange",this.refresh);
    this.reduced.addEventListener("change",this.refresh);
    art.addEventListener("load",this.refresh);
    this.refresh();
  }
  disconnectedCallback() {
    this.observer.disconnect();
    document.removeEventListener("visibilitychange",this.refresh);
    this.reduced.removeEventListener("change",this.refresh);
    art.removeEventListener("load",this.refresh);
    this.visible = false;
    this.refresh();
  }
  refresh = () => {
    clearTimeout(this.tick);
    if (!this.config || !this.isConnected || !this.visible || document.hidden || !art.naturalWidth) {
      clearTimeout(this.timer);
      this.scene = null;
      return;
    }
    const cfg = this.config;
    const l = language(this.ha);
    let next = choose(cfg,this.ha,new Date());
    if (isMeeting(next)) this.petUntil = 0;
    if (this.petUntil > Date.now()) next = "Petting";
    this.tick = setTimeout(this.refresh, this.petUntil > Date.now() ? this.petUntil-Date.now() : 60010-Date.now()%60000);
    const compact = !!cfg.compact;
    const title = cfg.name || "ESP Cat";
    const label = scenes[next][l];
    const text = JSON.stringify([title,next,label,compact,cfg.show_state]);
    if (text !== this.lastText) {
      this.lastText = text;
      this.card.toggleAttribute("compact",compact);
      this.card.toggleAttribute("meeting",isMeeting(next));
      const output = this.card.querySelector("output");
      output.hidden = !cfg.show_state;
      output.textContent = cfg.show_state ? label : "";
      this.button.setAttribute("aria-label",title+" · "+label);
      this.button.disabled = isMeeting(next);
    }
    if (next === this.scene && this.motion === this.reduced.matches) return;
    clearTimeout(this.timer);
    const waking = next !== "NightWork" || this.scene === "Sleep";
    this.scene = next;
    this.motion = this.reduced.matches;
    const [rest,pause,tracks,enter,weights] = clips[next];
    const pick = () => {
      if (!weights) return tracks[0];
      let random = Math.random()*weights.reduce((sum,n)=>sum+n,0);
      return tracks[weights.findIndex(weight => (random-=weight)<0)];
    };
    let track = this.motion ? [] : waking && enter?.length ? enter : pick();
    let index = 0;
    const draw = () => {
      const [id, delay] = track[index++] ?? [rest,pause];
      this.ctx.clearRect(0,0,48,46);
      this.ctx.drawImage(art,(id%8)*48,Math.floor(id/8)*46,48,46,0,0,48,46);
      if (this.motion) return;
      if (index > track.length || (!pause && index === track.length)) {
        track = pick();
        index = 0;
      }
      this.timer = setTimeout(draw,delay);
    };
    draw();
  };
}
if (!customElements.get("esp-cat-card")) {
  customElements.define("esp-cat-card-editor",CatEditor);
  customElements.define("esp-cat-card",EspCat);
  window.customCards ??= [];
  window.customCards.push({type:"esp-cat-card",name:"ESP Cat",description:"Animated pixel cat with an optional state label and Home Assistant triggers.",preview:true});
}
