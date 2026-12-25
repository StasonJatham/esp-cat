use esp_cat::animation::{
    self, BoundedText, V2Outcome, V2Reason, V2State, caps_json, lookup_animation, parse_pipe_state,
    parse_simple_react, response_json,
};
use esp_cat::pet::art::*;
use esp_cat::pet::reaction::{ACTION_TOKENS, EMOTION_TOKENS, EXPRESSIONS};
use esp_cat::pet::{ALL, Context, Engine, Id};
use esp_cat::state;

#[path = "../build/animation.rs"]
pub mod compiler;
#[path = "../build/duration.rs"]
mod duration;
#[path = "../build/json.rs"]
mod json;

struct RustFixture {
    clips: Vec<String>,
    expressions: Vec<String>,
    emotions: Vec<String>,
    actions: Vec<String>,
}

impl RustFixture {
    fn new() -> Self {
        let names: Vec<&str> = ALL.iter().map(|id| id.name()).collect();
        let clips = compiler::clips_from_ids(&names);
        Self {
            clips,
            expressions: EXPRESSIONS.iter().map(|(n, _)| n.to_string()).collect(),
            emotions: EMOTION_TOKENS.iter().map(|s| s.to_string()).collect(),
            actions: ACTION_TOKENS.iter().map(|s| s.to_string()).collect(),
        }
    }
    fn with_refs<T>(&self, f: impl FnOnce(&compiler::RustRegistry<'_>) -> T) -> T {
        let clips: Vec<&str> = self.clips.iter().map(String::as_str).collect();
        let expressions: Vec<&str> = self.expressions.iter().map(String::as_str).collect();
        let emotions: Vec<&str> = self.emotions.iter().map(String::as_str).collect();
        let actions: Vec<&str> = self.actions.iter().map(String::as_str).collect();
        let items: Vec<_> = ITEM_TOKENS
            .iter()
            .copied()
            .chain(Dish::ALL.iter().map(|d| d.token()))
            .collect();
        let neck = ["none", "scarf"];
        let props = [
            "none",
            "laptop",
            "bowl",
            "coins",
            "hearts",
            "butterfly",
            "door",
        ];
        let rust = compiler::RustRegistry {
            hat: HAT_TOKENS,
            glasses: GLASSES_TOKENS,
            item: &items,
            fur: FUR_TOKENS,
            build: BUILD_TOKENS,
            tail: TAIL_TOKENS,
            eyes: EYES_TOKENS,
            mouth: MOUTH_TOKENS,
            arms: ARMS_TOKENS,
            ears: EARS_TOKENS,
            head: HEAD_TOKENS,
            neck: &neck,
            props: &props,
            clips: &clips,
            expressions: &expressions,
            emotions: &emotions,
            actions: &actions,
        };
        f(&rust)
    }
}

const CHARACTER: &str = include_str!("../cat/character.v2.json");
const ANIMATIONS: &str = include_str!("../cat/animations.v2.json");

fn validate(c: &str, a: &str) -> Result<compiler::Registry, String> {
    let fixture = RustFixture::new();
    fixture.with_refs(|rust| compiler::validate_registry(c, a, rust))
}

fn ctx(hour: u8) -> Context {
    Context {
        online: true,
        hour,
        minute: 0,
        ..Context::default()
    }
}

fn pipe_parts() -> [&'static str; 14] {
    [
        "v2",
        "happy",
        "dance",
        "85",
        "0",
        "120",
        "look:crown,shades,none,orange,fluffy,classic",
        "face:happy,smile,upright,up_right,raised",
        "tracks:body:bounce:4:120:90:0:900;paw_left:wave:3:100:80:0:700;tail:wag:2:110:90:0:900;head:nod:2:100:85:60:700",
        "bubble:thought,pixel,stock_up,NVDA,187.42,+4.82%",
        "effects:coin_rain:60:4000",
        "transition:pop_in,settle,true",
        "85",
        "1000",
    ]
}

fn pipe_body(parts: &[&str; 14]) -> String {
    parts.join("|")
}

fn http_v2_state(body: &str, key: &str) -> String {
    format!(
        "POST /v2/state HTTP/1.1\r\nHost: panel\r\nX-Panel-Key: {}\r\nContent-Type: text/plain\r\nContent-Length: {}\r\n\r\n{}",
        key,
        body.len(),
        body
    )
}

#[test]
fn v2_engine_accepts_acks_and_resolves_defaults_overrides_clamps() {
    let c = ctx(10);
    let mut st = state::parse_v2_react(
        "POST /v2/react/happy/80/0/100/- HTTP/1.1\r\nX-Panel-Key: k\r\n\r\n",
        "k",
    )
    .unwrap();
    let mut engine = Engine::new(c, 0);
    assert_eq!(engine.react_v2(st, 0), V2Outcome::Accepted);
    let active = engine.v2_active().unwrap();
    assert_eq!(active.duration_ms, 2500);
    assert_eq!(active.until, 2500);
    assert_eq!(engine.frame.id, Id::ReactHappy);
    assert_eq!(engine.v2_composition(0).unwrap().emotion_token(), "happy");
    let mut t = 0;
    for _ in 0..300 {
        t = engine.due;
        engine.advance(c, t, 7);
        if engine.v2_active().is_none() {
            break;
        }
    }
    assert_eq!(t, 2500);
    assert!(engine.v2_active().is_none());
    assert_eq!(engine.frame.id, Id::Work);

    st.duration_ms = 500;
    let mut engine = Engine::new(c, 0);
    assert_eq!(engine.react_v2(st, 0), V2Outcome::Accepted);
    assert_eq!(engine.v2_active().unwrap().until, 500);

    st.duration_ms = 7;
    let mut engine = Engine::new(c, 0);
    assert_eq!(engine.react_v2(st, 0), V2Outcome::Accepted);
    assert_eq!(engine.v2_active().unwrap().until, 100);

    st.duration_ms = 999_999;
    let mut engine = Engine::new(c, 0);
    assert_eq!(engine.react_v2(st, 0), V2Outcome::Accepted);
    assert_eq!(engine.v2_active().unwrap().until, 600_000);

    let mut noop = V2State::defaults();
    noop.no_reaction = true;
    let mut engine = Engine::new(c, 0);
    assert_eq!(engine.react_v2(noop, 0), V2Outcome::NoReaction);
    assert!(engine.v2_active().is_none());
}

#[test]
fn v2_engine_rejections_meeting_offline_priority_cooldown_touch_and_touch_clear() {
    let c = ctx(10);
    let happy = parse_simple_react(&["happy", "50", "2000", "100", "-"]).unwrap();
    let mut meeting = c;
    meeting.meeting = true;
    let mut engine = Engine::new(meeting, 0);
    assert_eq!(engine.frame.id, Id::Meeting);
    assert_eq!(
        engine.react_v2(happy, 10),
        V2Outcome::Rejected(V2Reason::Meeting)
    );
    for _ in 0..20 {
        let t = engine.due;
        engine.advance(meeting, t, 3);
        assert_eq!(engine.frame.id, Id::Meeting);
    }
    let mut offline = c;
    offline.online = false;
    let mut engine = Engine::new(offline, 0);
    assert_eq!(
        engine.react_v2(happy, 10),
        V2Outcome::Rejected(V2Reason::Offline)
    );
    for (room, base) in [
        (Context { guard: true, ..c }, Id::Guard),
        (Context { door: true, ..c }, Id::Door),
    ] {
        let mut engine = Engine::new(room, 0);
        assert_eq!(engine.frame.id, base);
        assert_eq!(engine.react_v2(happy, 10), V2Outcome::Accepted);
        engine.advance(room, 2009, 3);
        assert!(engine.v2_active().is_some());
        assert_eq!(engine.frame.id, Id::ReactHappy);
        engine.advance(room, 2010, 3);
        assert!(engine.v2_active().is_none());
        assert_eq!(engine.frame.id, base);
        assert_eq!(engine.react_v2(happy, 3000), V2Outcome::Accepted);
        engine.sync(meeting, 3001);
        assert_eq!(engine.frame.id, Id::Meeting);
        assert!(engine.v2_active().is_none());
    }
    let mut cold = c;
    cold.cold = true;
    let mut engine = Engine::new(cold, 0);
    assert_eq!(engine.react_v2(happy, 10), V2Outcome::Accepted);
    assert_eq!(engine.frame.id, Id::ReactHappy);
    for _ in 0..200 {
        let t = engine.due;
        engine.advance(cold, t, 3);
        if engine.v2_active().is_none() {
            break;
        }
    }
    assert_eq!(engine.frame.id, Id::Cold);
    let mut engine = Engine::new(c, 0);
    assert_eq!(engine.react_v2(happy, 10), V2Outcome::Accepted);
    engine.sync(meeting, 100);
    assert!(engine.v2_active().is_none());
    assert_eq!(engine.frame.id, Id::Meeting);
    let mut engine = Engine::new(c, 0);
    assert_eq!(engine.react_v2(happy, 10), V2Outcome::Accepted);
    engine.sync(offline, 100);
    assert!(engine.v2_active().is_none());
    assert_eq!(engine.frame.id, Id::Disconnected);
    let mut engine = Engine::new(c, 0);
    assert_eq!(engine.react_v2(happy, 10), V2Outcome::Accepted);
    assert_eq!(
        engine.react_v2(happy, 50),
        V2Outcome::Rejected(V2Reason::Cooldown)
    );
    assert_eq!(
        engine.react_v2(
            parse_simple_react(&["dance", "50", "1000", "100", "-"]).unwrap(),
            50
        ),
        V2Outcome::Accepted
    );
    assert_eq!(engine.frame.id, Id::ReactDance);
    assert!(engine.touch(c, 100));
    assert!(engine.v2_active().is_none());
    assert_eq!(engine.frame.id, Id::Petting);
    assert_eq!(
        engine.react_v2(happy, 200),
        V2Outcome::Rejected(V2Reason::Touch)
    );
    let mut engine = Engine::new(c, 0);
    assert_eq!(engine.react_v2(happy, 100), V2Outcome::Accepted);
    engine.sync(meeting, 150);
    assert!(engine.v2_active().is_none());
    assert_eq!(engine.frame.id, Id::Meeting);
}

#[path = "animation_contract/runtime.rs"]
mod runtime;

#[cfg(feature = "debug-api")]
#[path = "animation_contract/debug_contract.rs"]
mod debug_contract;
#[path = "animation_contract/registry.rs"]
mod registry;
#[path = "animation_contract/widgets.rs"]
mod widgets;
#[path = "animation_contract/wire.rs"]
mod wire;
