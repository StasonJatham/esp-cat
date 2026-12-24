const scenes = {
  auto: ["Automatic", "Automatisch"],
  Work: ["Working", "Bei der Arbeit"],
  Meeting: ["In a meeting", "Im Meeting"],
  Guard: ["On patrol", "Auf Streife"],
  Morning: ["Waking up", "Aufwachen"],
  Lunch: ["Lunch break", "Mittagspause"],
  Sleep: ["Sleeping", "Schläft"],
  Coffee: ["Coffee break", "Kaffeepause"],
  Cold: ["Feeling cold", "Friert"],
  Door: ["Door open", "Tür offen"],
  Visitor: ["At the door", "Besuch"],
  Rain: ["Rainy", "Regen"],
  Snow: ["Snowy", "Schnee"],
  Sun: ["Sunny", "Sonnig"],
  ReactDance: ["Dancing", "Tanzt"],
  Petting: ["Purring", "Schnurrt"],
  Hearts: ["Happy", "Glücklich"],
  Disconnected: ["Offline", "Offline"],
};
const fields = {
  name: ["Name", "Name"],
  scene: ["Default animation", "Standardanimation"],
  compact: ["Show only the cat", "Nur die Katze anzeigen"],
  meeting: ["Meeting · always takes priority", "Meeting · hat immer Vorrang"],
  guard: ["Guard mode", "Wachmodus"],
  presence: ["Room occupied · off activates guard", "Raum belegt · aus aktiviert Wachmodus"],
  visitor: ["Visitor at the door", "Besuch vor der Tür"],
  door: ["Open door", "Offene Tür"],
  internet: ["Internet connected", "Internet verbunden"],
  temperature: ["Room temperature", "Raumtemperatur"],
  humidity: ["Humidity", "Luftfeuchtigkeit"],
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
function choose(config, hass, date) {
  const state = key => hass?.states?.[config[key]]?.state;
  if (state("meeting") === "on" || config.scene === "Meeting") return "Meeting";
  if (state("internet") === "off") return "Disconnected";
  if (state("visitor") === "on") return "Visitor";
  if (state("door") === "on") return "Door";
  if (state("guard") === "on" || state("presence") === "off") return "Guard";
  if (config.scene && config.scene !== "auto") return config.scene;
  const minute = localMinutes(hass?.config?.time_zone, date);
  if (minute < 360 || minute >= 1260) return "Sleep";
  if (minute < 540) return "Morning";
  if (minute >= 720 && minute < 750) return "Lunch";
  if (minute % 10 === 0) {
    const sky = state("weather");
    if (["rainy", "pouring", "lightning-rainy"].includes(sky)) return "Rain";
    if (["snowy", "snowy-rainy"].includes(sky)) return "Snow";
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
        {name:"name", selector:{text:{}}},
        {name:"scene", selector:{select:{mode:"dropdown",options:Object.entries(scenes).map(([value,label]) => ({value,label:label[l]}))}}},
        {name:"compact", selector:{boolean:{}}},
        entity("meeting",["input_boolean","binary_sensor","switch"]),
        group(l ? "Präsenz und Ereignisse" : "Presence and events",binary.slice(1).map(key => entity(key,["binary_sensor","input_boolean","switch"]))),
        group(l ? "Raumklima und Wetter" : "Climate and weather",[
          entity("temperature","sensor","temperature"), entity("humidity","sensor","humidity"), entity("weather","weather")
        ])
      ];
    }
    this.form.hass = this.ha;
    this.form.data = this.config;
  }
}
const art = new Image();
art.src = atlas;
const style = `
  :host{display:block;height:100%;--cat-accent:#e99440}
  ha-card{height:100%;min-height:148px;display:flex;flex-direction:column;box-sizing:border-box;overflow:hidden}
  header,footer{display:flex;align-items:center;gap:8px;padding:14px 16px}
  header{padding-bottom:2px;justify-content:space-between}
  strong{min-width:0;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;font-size:15px;font-weight:600}
  output{font-size:12px;line-height:24px;padding:0 10px;border-radius:12px;white-space:nowrap;background:color-mix(in srgb,var(--cat-accent) 15%,transparent);color:var(--primary-text-color)}
  ha-card[meeting]{--cat-accent:var(--error-color,#dc4343)}
  button{position:relative;display:grid;place-items:center;flex:1 1 160px;min-height:84px;cursor:pointer;background:none;padding:0;margin:6px;border:0;border-radius:12px}
  button:focus-visible{outline:2px solid var(--primary-color)}
  canvas{position:absolute;height:100%;max-width:100%;object-fit:contain;image-rendering:pixelated}
  button:before{content:"";position:absolute;bottom:1%;width:min(54%,154px);height:7%;background:var(--primary-text-color);opacity:.07;border-radius:50%}
  footer{justify-content:center;gap:22px;padding:10px 0 14px;font-size:14px;font-weight:500;font-variant-numeric:tabular-nums}
  span{display:inline-flex;align-items:center;gap:5px}
  ha-icon{--mdc-icon-size:18px;color:var(--cat-accent)}
  span+span ha-icon{color:#55a9da}
  [hidden]{display:none}
  ha-card[compact]{border:0;box-shadow:none;background:none;min-height:80px}
  ha-card[compact] button{flex-basis:120px}
  button:disabled{cursor:default}
  ha-card{container-type:inline-size}
  @container(max-width:220px){
    header{padding:10px 10px 0;gap:4px}
    strong{font-size:13px}
    output{font-size:11px;padding:0 6px}
    footer{gap:10px;font-size:12px}
  }
`;
class EspCat extends HTMLElement {
  static getConfigElement() { return document.createElement("esp-cat-card-editor"); }
  static getStubConfig() { return {name:"ESP Cat",scene:"auto",compact:false}; }
  getCardSize() { return this.config?.compact ? 3 : 5; }
  getGridOptions() { return {columns:6,rows:this.config?.compact ? 3 : 5,min_columns:4,min_rows:this.config?.compact ? 2 : 4}; }
  constructor() {
    super();
    const root = this.attachShadow({mode:"open"});
    root.innerHTML = `<style>${style}</style><ha-card>
      <header><strong></strong><output></output></header>
      <button type="button"><canvas width="48" height="40"></canvas></button>
      <footer><span><ha-icon icon="mdi:thermometer"></ha-icon><bdi></bdi></span>
      <span><ha-icon icon="mdi:water-percent"></ha-icon><bdi></bdi></span></footer>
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
      if (this.scene === "Meeting") return;
      this.petUntil = Date.now()+2600;
      this.refresh();
    };
  }
  setConfig(config) {
    if (config.scene && !Object.hasOwn(scenes, config.scene)) throw new Error("Unknown ESP Cat animation");
    this.config = config;
    this.inputs = [...binary,"temperature","humidity","weather"].map(key=>config[key]).filter(Boolean);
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
    if (next === "Meeting") this.petUntil = 0;
    if (this.petUntil > Date.now()) next = "Petting";
    this.tick = setTimeout(this.refresh, this.petUntil > Date.now() ? this.petUntil-Date.now() : 60010-Date.now()%60000);
    const compact = !!cfg.compact;
    const title = cfg.name || "ESP Cat";
    const label = scenes[next][l];
    const values = ["temperature","humidity"].map(key => {
      const state = this.ha?.states?.[cfg[key]];
      if (!state || ["unavailable","unknown"].includes(state.state)) return "";
      return this.ha.formatEntityState?.(state) ?? state.state;
    });
    const text = JSON.stringify([title,label,compact,...values]);
    if (text !== this.lastText) {
      this.lastText = text;
      this.card.toggleAttribute("compact",compact);
      this.card.toggleAttribute("meeting",next === "Meeting");
      this.card.querySelector("header").hidden = compact;
      this.card.querySelector("strong").textContent = title;
      this.card.querySelector("output").textContent = label;
      this.button.setAttribute("aria-label",title+" · "+label);
      this.button.disabled = next === "Meeting";
      this.card.querySelector("footer").hidden = compact || !values.some(Boolean);
      this.card.querySelectorAll("bdi").forEach((el,i) => {
        el.parentElement.hidden = !values[i];
        el.textContent = values[i];
      });
    }
    if (next === this.scene && this.motion === this.reduced.matches) return;
    clearTimeout(this.timer);
    this.scene = next;
    this.motion = this.reduced.matches;
    const [offset,pause,tracks] = clips[next];
    let track = [];
    let index = 0;
    const draw = () => {
      const [frame, delay] = track[index++] ?? [0,pause];
      const id = offset+frame;
      this.ctx.clearRect(0,0,48,40);
      this.ctx.drawImage(art,(id%8)*48,Math.floor(id/8)*40,48,40,0,0,48,40);
      if (this.motion) return;
      if (index > track.length) {
        track = tracks[Math.floor(Math.random()*tracks.length)] ?? [];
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
  window.customCards.push({type:"esp-cat-card",name:"ESP Cat",description:"Animated pixel cat with optional meeting, presence, climate and weather sensors.",preview:true});
}
