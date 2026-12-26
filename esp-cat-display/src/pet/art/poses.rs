use super::*;

pub fn sitting(f: usize) -> Pose {
    Pose {
        posture: Posture::Sit,
        x: 20 + (f == 11) as i32,
        y: 2 - (f == 10) as i32,
        gaze: (f == 11) as i32,
        gaze_y: -((f == 10) as i32),
        eyes: match f {
            1 => Eyes::Half,
            2 => Eyes::Closed,
            _ => Eyes::Open,
        },
        twitch: f == 5,
        mouth: 0,
        milk_foam: false,
        tail: match f {
            3 | 5 => 2,
            4 => 4,
            7 => 1,
            8 => 2,
            _ => 0,
        },
        stretch: 0,
        curl: None,
        typing: 0,
        prop: Prop::None,
        paint: |_, _| {},
        look: CatLook::DEFAULT,
        intensity: 50,
        blink: 0,
        brow: Brow::Neutral,
        head_dx: 0,
        head_dy: 0,
        ear_l: 0,
        ear_r: 0,
        paw_l: 0,
        paw_r: 0,
        swat: 0,
        leg_l: 0,
        leg_r: 0,
        breath: 0,
        tail_curl: 0,
        markings: Marking::Tabby,
        whiskers: true,
        effects: [Effect::None; EFFECT_LIMIT],
        paw_item_l: Item::None,
        paw_item_r: Item::None,
    }
}
pub fn bob(f: usize) -> Pose {
    Pose {
        y: [2, 1, 2, 3][f],
        ..sitting(f)
    }
}
pub fn bend(f: usize) -> i32 {
    match f {
        6 => 1,
        7 | 9 => 2,
        8 => 3,
        _ => 0,
    }
}
pub const TRACK_BLINK: u16 = 1 << 0;
pub const TRACK_BREATHE: u16 = 1 << 1;
pub const TRACK_NOD: u16 = 1 << 2;
pub const TRACK_REACH: u16 = 1 << 3;
pub const TRACK_BOUNCE: u16 = 1 << 4;
pub const TRACK_WALK: u16 = 1 << 5;
pub const TRACK_LOOK: u16 = 1 << 6;
pub const TRACK_CHEW: u16 = 1 << 7;
pub const TRACK_TAIL: u16 = 1 << 8;
pub const TRACK_EARS: u16 = 1 << 9;
pub const TRACK_SPEAK: u16 = 1 << 10;
pub const TRACK_SWAY: u16 = 1 << 11;
pub const TRACK_TAP: u16 = 1 << 12;
pub const TRACK_ALL: u16 = (1 << 13) - 1;
pub const DANCE_TRACKS: u16 =
    TRACK_BOUNCE | TRACK_SWAY | TRACK_REACH | TRACK_TAIL | TRACK_EARS | TRACK_BLINK | TRACK_BREATHE;
pub const SIP_TRACKS: u16 = TRACK_CHEW | TRACK_BLINK | TRACK_BREATHE | TRACK_TAIL | TRACK_NOD;
pub const WORK_TRACKS: u16 =
    TRACK_TAP | TRACK_LOOK | TRACK_BLINK | TRACK_BREATHE | TRACK_NOD | TRACK_EARS;
pub const MEETING_TRACKS: u16 =
    TRACK_SPEAK | TRACK_EARS | TRACK_NOD | TRACK_BLINK | TRACK_BREATHE | TRACK_TAIL;
pub const SLEEP_TRACKS: u16 = TRACK_BREATHE | TRACK_TAIL | TRACK_EARS;
pub const STOCK_TRACKS: u16 =
    TRACK_BOUNCE | TRACK_REACH | TRACK_BLINK | TRACK_BREATHE | TRACK_TAIL | TRACK_SPEAK;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Idle,
    Anticipation,
    Action,
    Recovery,
}
pub const PHASES: [Phase; 4] = [
    Phase::Idle,
    Phase::Anticipation,
    Phase::Action,
    Phase::Recovery,
];
impl Phase {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Anticipation => "anticipation",
            Self::Action => "action",
            Self::Recovery => "recovery",
        }
    }
    pub fn index(self) -> usize {
        match self {
            Self::Idle => 0,
            Self::Anticipation => 1,
            Self::Action => 2,
            Self::Recovery => 3,
        }
    }
}
const WAVE16: [i32; 16] = [
    0, 38, 71, 92, 100, 92, 71, 38, 0, -38, -71, -92, -100, -92, -71, -38,
];
pub fn wave(step: u32) -> i32 {
    WAVE16[(step & 15) as usize]
}
pub fn wave_ms(t_ms: u32, period_ms: u32) -> i32 {
    if period_ms == 0 {
        return 0;
    }
    wave(((t_ms % period_ms) * 16) / period_ms)
}
pub fn intensity_clamped(i: u8) -> u8 {
    i.min(100)
}
pub fn scale_amp(base: i32, intensity: u8) -> i32 {
    let pct = 25 + 75 * (intensity_clamped(intensity) as i32) / 100;
    let num = base * pct;
    if num >= 0 {
        (num + 50) / 100
    } else {
        -((-num + 50) / 100)
    }
}
pub fn cycle_ms(intensity: u8) -> u32 {
    1800 - 900 * (intensity_clamped(intensity) as u32) / 100
}
pub fn phase_bounds(intensity: u8) -> [u32; 4] {
    let i = intensity_clamped(intensity) as u32;
    let c = cycle_ms(intensity);
    let idle = c * (30 - 12 * i / 100) / 100;
    let antic = c * (22 - 10 * i / 100) / 100;
    let action = c * (28 + 12 * i / 100) / 100;
    let end_action = (idle + antic + action).min(c);
    [idle, idle + antic, end_action, c]
}
pub fn phase_at(t_ms: u32, intensity: u8) -> (Phase, u8) {
    let b = phase_bounds(intensity);
    let t = t_ms % b[3];
    let (phase, start, end) = if t < b[0] {
        (Phase::Idle, 0, b[0])
    } else if t < b[1] {
        (Phase::Anticipation, b[0], b[1])
    } else if t < b[2] {
        (Phase::Action, b[1], b[2])
    } else {
        (Phase::Recovery, b[2], b[3])
    };
    let pct = if end > start {
        (((t - start) * 100) / (end - start)).min(100) as u8
    } else {
        0
    };
    (phase, pct)
}
pub fn phase_span(t_ms: u32) -> (Phase, u8) {
    phase_at(t_ms, 50)
}
pub fn transition_offset(enter: Transition, elapsed_ms: u32) -> (i32, u8) {
    match enter {
        Transition::None | Transition::RestorePrevious => (0, 0),
        Transition::PopIn => {
            if elapsed_ms < 70 {
                (2, 1)
            } else if elapsed_ms < 150 {
                (-1, 0)
            } else {
                (0, 0)
            }
        }
        Transition::Settle => {
            if elapsed_ms < 90 {
                (-1, 1)
            } else if elapsed_ms < 190 {
                (1, 0)
            } else {
                (0, 0)
            }
        }
        Transition::Fade => {
            if elapsed_ms < 60 {
                (1, 2)
            } else if elapsed_ms < 120 {
                (0, 1)
            } else {
                (0, 0)
            }
        }
        Transition::Slide => {
            if elapsed_ms < 80 {
                (1, 0)
            } else if elapsed_ms < 160 {
                (-1, 0)
            } else {
                (0, 0)
            }
        }
    }
}
pub fn apply_transition(
    mut pose: Pose,
    enter: Transition,
    exit: Transition,
    elapsed_ms: u32,
    total_ms: u32,
) -> Pose {
    let (dy, blink) = transition_offset(enter, elapsed_ms);
    pose.y = (pose.y + dy).clamp(0, 8);
    if blink > 0 && pose.blink == 0 {
        pose.blink = blink;
    }
    if exit != Transition::None && total_ms > elapsed_ms {
        let remain = total_ms - elapsed_ms;
        if remain < 190 {
            let (sdy, _) = transition_offset(exit, remain);
            pose.y = (pose.y + sdy).clamp(0, 8);
        }
    }
    pose
}
pub fn apply_track(mut pose: Pose, track: Track, t_ms: u32, base_intensity: u8) -> Pose {
    if t_ms < track.delay_ms as u32 {
        return pose;
    }
    let t = t_ms - track.delay_ms as u32;
    let intensity = if track.intensity == 0 {
        intensity_clamped(base_intensity)
    } else {
        intensity_clamped(track.intensity)
    };
    let speed = track.speed_pct.clamp(25, 200) as u32;
    let t = (t * speed) / 100;
    let repeat = track.repeat.clamp(1, 16) as u32;
    let dur = if track.duration_ms == 0 {
        900
    } else {
        (track.duration_ms as u32).clamp(100, MAX_TRACK_DURATION_MS as u32)
    };
    let local = t % dur.max(1);
    let mask = match (track.target, track.motion) {
        (Target::Body, MotionKind::Bounce) => TRACK_BOUNCE,
        (Target::Body, MotionKind::Dance) => TRACK_BOUNCE | TRACK_SWAY,
        (Target::Body, MotionKind::Shiver) | (Target::Body, MotionKind::Sway) => TRACK_SWAY,
        (Target::Body, MotionKind::Walk) => TRACK_WALK,
        (Target::Body, MotionKind::Breathe) => TRACK_BREATHE,
        (Target::Body, MotionKind::Idle) => TRACK_BREATHE,
        (Target::Head, MotionKind::Nod | MotionKind::Tilt) => TRACK_NOD,
        (Target::Head, MotionKind::Look | MotionKind::Turn) => TRACK_LOOK,
        (Target::PawLeft | Target::PawRight, MotionKind::Wave | MotionKind::Reach) => TRACK_REACH,
        (Target::PawLeft | Target::PawRight, MotionKind::Tap) => TRACK_TAP,
        (Target::PawLeft | Target::PawRight, MotionKind::Idle) => 0,
        (Target::HindLeft | Target::HindRight, MotionKind::Walk) => TRACK_WALK,
        (Target::Tail, MotionKind::Wag | MotionKind::Swish | MotionKind::Twitch) => TRACK_TAIL,
        (Target::Ears, MotionKind::Perk | MotionKind::Twitch | MotionKind::Flick) => TRACK_EARS,
        (Target::Eyes, MotionKind::Blink | MotionKind::Sleep) => TRACK_BLINK,
        (Target::Eyes, MotionKind::Look) => TRACK_LOOK,
        (Target::Mouth, MotionKind::Chew) | (Target::ItemMouth, MotionKind::Sip) => TRACK_CHEW,
        (Target::Mouth, MotionKind::Talk | MotionKind::Speak | MotionKind::Purr) => TRACK_SPEAK,
        _ => 0,
    };
    pose.intensity = intensity;
    if mask == 0 {
        return pose;
    }
    let orig_arms = pose.look.arms;
    let scaled_t = (local * repeat) % dur.max(1);
    pose = apply_tracks(pose, scaled_t, intensity, mask);
    match (track.target, track.motion) {
        (Target::PawLeft, MotionKind::Wave) | (Target::PawLeft, MotionKind::Reach) => {
            pose.look.arms = orig_arms;
            pose.paw_r = 0;
        }
        (Target::PawRight, MotionKind::Wave) | (Target::PawRight, MotionKind::Reach) => {
            pose.look.arms = orig_arms;
            pose.paw_l = 0;
        }
        (Target::PawLeft, MotionKind::Tap) => pose.paw_r = pose.paw_r.min(0),
        (Target::PawRight, MotionKind::Tap) => pose.paw_l = pose.paw_l.min(0),
        _ => {}
    }
    pose
}
pub fn apply_tracks(mut pose: Pose, t_ms: u32, intensity: u8, tracks: u16) -> Pose {
    let i = intensity_clamped(intensity);
    pose.intensity = i;
    let (phase, pct) = phase_at(t_ms, i);
    let (action_mix, antic_mix) = match phase {
        Phase::Idle => (0i32, 0i32),
        Phase::Anticipation => (0, pct as i32),
        Phase::Action => (100, 0),
        Phase::Recovery => (100 - pct as i32, 0),
    };
    let active = action_mix > 0;
    if tracks & TRACK_BREATHE != 0 {
        let amp = scale_amp(2, i);
        let w = wave_ms(t_ms, 1600 - 8 * i as u32);
        pose.breath = ((w * amp + if w >= 0 { 50 } else { -50 }) / 100).clamp(-2, 2);
    }
    if tracks & TRACK_BLINK != 0 && pose.eyes != Eyes::Closed {
        let period = 2400 - 12 * i as u32;
        let bt = (t_ms + 730) % period;
        pose.blink = if bt < 60 {
            2
        } else if bt < 125 || bt >= period - 70 {
            1
        } else {
            0
        };
    }
    if tracks & TRACK_BOUNCE != 0 && active {
        let amp = scale_amp(3, i);
        let w = wave_ms(t_ms, 360 - 120 * i as u32 / 100);
        let lift = ((w.abs() * amp * action_mix) / 10000).max(0);
        let crouch = if !active && antic_mix > 0 {
            (scale_amp(1, i) * antic_mix) / 100
        } else {
            0
        };
        pose.y = (pose.y - lift + crouch).clamp(0, 8);
    } else if tracks & TRACK_BOUNCE != 0 && phase == Phase::Anticipation {
        let crouch = (scale_amp(1, i) * antic_mix) / 100;
        pose.y = (pose.y + crouch).clamp(0, 8);
    }
    if tracks & TRACK_SWAY != 0 && active {
        let amp = scale_amp(3, i);
        let w = wave_ms(t_ms, 620 - 180 * i as u32 / 100);
        let dx = (w * amp * action_mix) / 10000;
        pose.x = (pose.x + dx).clamp(12, 28);
        pose.tail_curl = (w * scale_amp(2, i)) / 100;
    }
    if tracks & TRACK_NOD != 0 && active {
        let amp = scale_amp(2, i).max(0);
        let w = wave_ms(t_ms, 520 - 160 * i as u32 / 100);
        pose.head_dy = (((w + 100) * amp * action_mix) / 20000).clamp(0, 2);
        if w > 60 {
            pose.ear_l = 1;
            pose.ear_r = 1;
        }
    }
    if tracks & TRACK_REACH != 0 && active {
        let amp = scale_amp(4, i).max(0);
        let wl = wave_ms(t_ms, 640 - 160 * i as u32 / 100);
        let wr = wave_ms(t_ms + 160, 640 - 160 * i as u32 / 100);
        let lift_l = ((wl.max(0) * amp * action_mix) / 10000).clamp(0, 5);
        let lift_r = ((wr.max(0) * amp * action_mix) / 10000).clamp(0, 5);
        pose.paw_l = lift_l;
        pose.paw_r = lift_r;
        if lift_r > 0 {
            pose.look.arms = Arms::Wave;
        }
    } else if tracks & TRACK_REACH != 0 && phase == Phase::Anticipation {
        pose.paw_l = (scale_amp(1, i) * antic_mix / 100).clamp(0, 2);
    }
    if tracks & TRACK_TAP != 0 && active {
        let amp = scale_amp(2, i).max(0);
        let beat = (t_ms / (180 - 60 * i as u32 / 100)).max(1);
        let l = if beat & 1 == 0 { amp } else { 0 };
        let r = if beat & 1 == 1 { amp } else { 0 };
        pose.paw_l = l * action_mix / 100;
        pose.paw_r = r * action_mix / 100;
    }
    if tracks & TRACK_WALK != 0 && active {
        let amp = scale_amp(2, i).max(0);
        let w = wave_ms(t_ms, 360 - 120 * i as u32 / 100);
        let step = ((w + 100) * amp * action_mix) / 20000;
        pose.leg_l = step.clamp(0, 2);
        pose.leg_r = (amp - step).clamp(0, 2);
        pose.x = (pose.x + if w > 0 { 1 } else { -1 }).clamp(12, 28);
    }
    if tracks & TRACK_LOOK != 0 {
        let cycle = cycle_ms(i);
        let slot = (t_ms / cycle) % 6;
        let target = [-1i32, 0, 1, 1, -1, 0][slot as usize];
        if active {
            let dx = target * scale_amp(1, i).clamp(1, 2);
            pose.gaze = dx.clamp(-1, 1);
            pose.gaze_y = if slot == 2 || slot == 3 { -1 } else { 0 };
            pose.head_dx = (dx / 2).clamp(-1, 1);
        } else if phase == Phase::Anticipation {
            pose.gaze = 0;
            pose.gaze_y = 0;
            pose.head_dx = 0;
        }
    }
    if tracks & TRACK_CHEW != 0 && active {
        let c = ((pct as u32 * 4) / 100) % 2;
        pose.mouth = if c == 0 { 1 } else { 2 };
        pose.look.mouth = Mouth::Chew;
    }
    if tracks & TRACK_SPEAK != 0 && active {
        let pulse = wave_ms(t_ms, 220 - 60 * i as u32 / 100) > -20;
        pose.mouth = if pulse { 2 } else { 1 };
        pose.look.mouth = Mouth::Open;
        pose.head_dy = (pose.head_dy + if pulse { 1 } else { 0 }).min(2);
    }
    if tracks & TRACK_TAIL != 0 {
        let amp = scale_amp(5, i).max(1);
        let w = wave_ms(t_ms, 720 - 220 * i as u32 / 100);
        let active_amp = if active || tracks & TRACK_BOUNCE == 0 {
            100
        } else {
            35
        };
        let sw = ((w + 100) * amp * active_amp) / 20000;
        pose.tail = sw.clamp(0, 5);
        pose.tail_curl = ((w * scale_amp(1, i)) / 100).clamp(-1, 1);
        if pose.curl.is_some() && active {
            pose.tail = ((w.abs() * amp * action_mix) / 10000).clamp(0, 3);
        }
    }
    if tracks & TRACK_EARS != 0 {
        let flick = active || (t_ms % 1300) < 170;
        if flick {
            let amp = scale_amp(2, i).max(1);
            let l = wave_ms(t_ms, 760);
            let r = wave_ms(t_ms + 190, 760);
            pose.ear_l = (l * amp / 100).clamp(-1, 2);
            pose.ear_r = (r * amp / 100).clamp(-1, 2);
        }
    }
    if active && i >= 70 {
        if pose.brow == Brow::Neutral {
            pose.brow = Brow::Raised;
        }
    } else if active && i <= 25 && pose.brow == Brow::Neutral {
        pose.brow = Brow::Sad;
    }
    pose
}
pub fn apply_track_list(
    mut pose: Pose,
    tracks: &[Track],
    t_ms: u32,
    intensity: u8,
    speed_pct: u8,
) -> Pose {
    let i = intensity_clamped(intensity);
    pose.intensity = i;
    let speed = speed_pct.clamp(25, 200) as u32;
    let scaled_t = (t_ms * speed) / 100;
    for &track in tracks.iter().take(TRACK_LIMIT) {
        let mut t = track;
        if t.intensity == 0 {
            t.intensity = i;
        }
        t.speed_pct = ((t.speed_pct as u32 * speed) / 100).clamp(25, 200) as u8;
        pose = apply_track(pose, t, scaled_t, i);
    }
    pose
}
pub const MODERN_MOTION_TOKENS: &[(&str, u16)] = &[
    ("bounce", TRACK_BOUNCE),
    ("dance", TRACK_BOUNCE | TRACK_SWAY),
    ("shiver", TRACK_SWAY),
    ("wave", TRACK_REACH),
    ("wag", TRACK_TAIL),
    ("swish", TRACK_TAIL),
    ("twitch", TRACK_TAIL | TRACK_EARS),
    ("nod", TRACK_NOD),
    ("tilt", TRACK_NOD),
    ("blink", TRACK_BLINK),
    ("breathe", TRACK_BREATHE),
    ("reach", TRACK_REACH),
    ("walk", TRACK_WALK),
    ("look", TRACK_LOOK),
    ("turn", TRACK_LOOK),
    ("chew", TRACK_CHEW),
    ("talk", TRACK_SPEAK),
    ("speak", TRACK_SPEAK),
    ("purr", TRACK_SPEAK),
    ("sway", TRACK_SWAY),
    ("tap", TRACK_TAP),
    ("perk", TRACK_EARS),
    ("flick", TRACK_EARS),
    ("sip", TRACK_CHEW),
    ("sleep", TRACK_BLINK),
    ("idle", TRACK_BREATHE),
];
pub fn motion_track_mask(name: &str) -> Option<u16> {
    MODERN_MOTION_TOKENS
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, m)| *m)
}
#[path = "posture.rs"]
mod posture;
pub use posture::Posture;
