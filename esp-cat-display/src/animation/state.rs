use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum V2ParseError {
    Malformed,
    Reject(V2Reason),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BoundedText<const N: usize> {
    pub len: u8,
    pub bytes: [u8; N],
}

impl<const N: usize> BoundedText<N> {
    pub const fn empty() -> Self {
        Self {
            len: 0,
            bytes: [0; N],
        }
    }
    pub fn try_from_str(s: &str) -> Option<Self> {
        let b = s.as_bytes();
        if b.len() > N {
            return None;
        }
        let mut out = [0u8; N];
        let mut i = 0;
        while i < b.len() {
            out[i] = b[i];
            i += 1;
        }
        Some(Self {
            len: b.len() as u8,
            bytes: out,
        })
    }
    pub fn from_bytes(b: &[u8]) -> Option<Self> {
        if b.len() > N {
            return None;
        }
        let mut out = [0u8; N];
        let mut i = 0;
        while i < b.len() {
            out[i] = b[i];
            i += 1;
        }
        Some(Self {
            len: b.len() as u8,
            bytes: out,
        })
    }
    pub fn as_str(&self) -> &str {
        core::str::from_utf8(&self.bytes[..self.len as usize]).unwrap_or("")
    }
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes[..self.len as usize]
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BubbleState {
    pub kind: u8,
    pub style: u8,
    pub icon: u8,
    pub text: BoundedText<24>,
    pub value: BoundedText<16>,
    pub secondary: BoundedText<16>,
}

impl BubbleState {
    pub const fn none() -> Self {
        Self {
            kind: 0,
            style: 0,
            icon: 0,
            text: BoundedText::empty(),
            value: BoundedText::empty(),
            secondary: BoundedText::empty(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TrackState {
    pub target: u8,
    pub motion: u8,
    pub repeat: u8,
    pub speed_pct: u16,
    pub intensity: u8,
    pub delay_ms: u32,
    pub duration_ms: u32,
}

impl TrackState {
    pub const fn empty() -> Self {
        Self {
            target: 0,
            motion: 0,
            repeat: 1,
            speed_pct: 100,
            intensity: 50,
            delay_ms: 0,
            duration_ms: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EffectState {
    pub kind: u8,
    pub intensity: u8,
    pub duration_ms: u32,
}

impl EffectState {
    pub const fn empty() -> Self {
        Self {
            kind: 0,
            intensity: 50,
            duration_ms: 1000,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TransitionState {
    pub enter: u8,
    pub exit: u8,
    pub restore_previous: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct V2State {
    pub animation: u8,
    pub no_reaction: bool,
    pub emotion: Option<u8>,
    pub action: Option<u8>,
    pub intensity: u8,
    pub duration_ms: u32,
    pub speed_pct: u16,
    pub look: [Option<u8>; 6],
    pub face: [Option<u8>; 5],
    pub tracks: [TrackState; 8],
    pub track_count: u8,
    pub bubble: BubbleState,
    pub bubble_set: bool,
    pub effects: [EffectState; 4],
    pub effect_count: u8,
    pub transition: TransitionState,
    pub transition_set: bool,
    pub signature: u32,
    pub priority: u16,
    pub cooldown_ms: u32,
}

impl V2State {
    pub const fn defaults() -> Self {
        Self {
            animation: V2_DEFAULT_ANIMATION,
            no_reaction: false,
            emotion: None,
            action: None,
            intensity: 50,
            duration_ms: 0,
            speed_pct: 100,
            look: [None; 6],
            face: [None; 5],
            tracks: [TrackState::empty(); 8],
            track_count: 0,
            bubble: BubbleState::none(),
            bubble_set: false,
            effects: [EffectState::empty(); 4],
            effect_count: 0,
            transition: TransitionState {
                enter: 0,
                exit: 0,
                restore_previous: true,
            },
            transition_set: false,
            signature: 0,
            priority: 85,
            cooldown_ms: 0,
        }
    }
    pub fn resolved_duration_ms(&self) -> u32 {
        if self.duration_ms != 0 {
            return self.duration_ms.clamp(100, 600_000);
        }
        match V2_ANIMATIONS.get(self.animation as usize) {
            Some(a) => a.default_duration_ms,
            None => V2_DEFAULTS.duration_ms,
        }
    }
    pub fn animation_name(&self) -> &'static str {
        animation_name(self.animation)
    }
}

fn parse_dec(s: &str) -> Option<u64> {
    if s.is_empty() {
        return None;
    }
    let mut n = 0u64;
    for b in s.bytes() {
        if !b.is_ascii_digit() {
            return None;
        }
        n = n.checked_mul(10)?.checked_add((b - b'0') as u64)?;
    }
    Some(n)
}

fn safe_path_text_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'.' || b == b'-'
}

fn pipe_text_char(b: u8) -> bool {
    (0x20..=0x7e).contains(&b) && !matches!(b, b'|' | b',' | b':' | b';')
}

fn parse_text_token<const N: usize>(s: &str, hex: bool) -> Result<BoundedText<N>, V2ParseError> {
    if s == "-" {
        return Ok(BoundedText::empty());
    }
    let width = if hex { 2 } else { 1 };
    if s.len() > N * width {
        return Err(V2ParseError::Reject(V2Reason::LimitExceeded));
    }
    if s.is_empty() || !s.is_ascii() || !s.len().is_multiple_of(width) {
        return Err(V2ParseError::Malformed);
    }
    if !hex {
        if !s.bytes().all(pipe_text_char) {
            return Err(V2ParseError::Malformed);
        }
        return BoundedText::from_bytes(s.as_bytes()).ok_or(V2ParseError::Malformed);
    }
    let (bytes, len) = crate::notice::decode_hex::<N>(s).ok_or(V2ParseError::Malformed)?;
    let value = core::str::from_utf8(&bytes[..len]).map_err(|_| V2ParseError::Malformed)?;
    if !value.chars().all(|c| crate::notice::glyph_id(c).is_some()) {
        return Err(V2ParseError::Malformed);
    }
    Ok(BoundedText {
        bytes,
        len: len as u8,
    })
}

fn parse_track_token(tokens: &[&str], s: &str) -> Result<u8, V2ParseError> {
    if s == "-" {
        return Err(V2ParseError::Malformed);
    }
    token_id(tokens, s).ok_or(V2ParseError::Reject(V2Reason::UnknownToken))
}

pub fn parse_simple_react(parts: &[&str; 5]) -> Result<V2State, V2ParseError> {
    let [animation, intensity, duration, speed, text] = parts;
    if animation.is_empty()
        || animation.len() > 32
        || !animation.bytes().all(safe_path_text_char)
        || animation.bytes().next() == Some(b'-')
    {
        return Err(V2ParseError::Malformed);
    }
    let intensity_n = parse_dec(intensity).ok_or(V2ParseError::Malformed)?;
    if intensity_n > 100 {
        return Err(V2ParseError::Malformed);
    }
    let speed_n = parse_dec(speed).ok_or(V2ParseError::Malformed)?;
    if !(25..=200).contains(&speed_n) {
        return Err(V2ParseError::Malformed);
    }
    let duration_n = if *duration == "-" {
        0
    } else {
        parse_dec(duration).ok_or(V2ParseError::Malformed)?
    };
    let duration_ms = if duration_n == 0 {
        0
    } else {
        duration_n.clamp(100, 600_000) as u32
    };
    if *text != "-"
        && (text.is_empty() || text.len() > 24 || !text.bytes().all(safe_path_text_char))
    {
        return Err(V2ParseError::Malformed);
    }
    if *animation == "no_reaction" {
        let mut st = V2State::defaults();
        st.no_reaction = true;
        st.animation = V2_DEFAULT_ANIMATION;
        st.intensity = 50;
        st.duration_ms = 0;
        st.speed_pct = 100;
        return Ok(st);
    }
    let anim_idx =
        lookup_animation(animation).ok_or(V2ParseError::Reject(V2Reason::UnknownAnimation))?;
    let mut st = V2State::defaults();
    st.animation = anim_idx;
    st.intensity = intensity_n as u8;
    st.duration_ms = duration_ms;
    st.speed_pct = speed_n as u16;
    st.priority = V2_ANIMATIONS[anim_idx as usize].priority;
    st.cooldown_ms = V2_ANIMATIONS[anim_idx as usize].cooldown_ms;
    if *text != "-" {
        let b = text.as_bytes();
        let mut out = [0u8; 24];
        for (i, c) in b.iter().enumerate() {
            out[i] = if *c == b'_' { b' ' } else { *c };
        }
        let anim = &V2_ANIMATIONS[anim_idx as usize];
        let kind = if anim.bubble.kind != 0 {
            anim.bubble.kind
        } else {
            token_id(V2_BUBBLE_TYPE_TOKENS, "thought").unwrap_or(0)
        };
        let style = if anim.bubble.style != 0 {
            anim.bubble.style
        } else {
            token_id(V2_BUBBLE_STYLE_TOKENS, "pixel").unwrap_or(0)
        };
        st.bubble = BubbleState {
            kind,
            style,
            icon: anim.bubble.icon,
            text: BoundedText {
                len: b.len() as u8,
                bytes: out,
            },
            value: BoundedText::empty(),
            secondary: BoundedText::empty(),
        };
        st.bubble_set = true;
    }
    Ok(st)
}

fn split_fixed<const N: usize>(s: &str, sep: u8) -> Result<[&str; N], V2ParseError> {
    let mut out = [""; N];
    let mut count = 0usize;
    for part in s.split(sep as char) {
        if count >= N {
            return Err(V2ParseError::Malformed);
        }
        out[count] = part;
        count += 1;
    }
    if count != N {
        return Err(V2ParseError::Malformed);
    }
    Ok(out)
}

pub fn parse_pipe_state(body: &str) -> Result<V2State, V2ParseError> {
    if body.len() > 1024 {
        return Err(V2ParseError::Reject(V2Reason::LimitExceeded));
    }
    let mut fields = [""; 14];
    let mut n = 0usize;
    for part in body.split('|') {
        if n >= 14 {
            return Err(V2ParseError::Malformed);
        }
        fields[n] = part;
        n += 1;
    }
    if n != 14 {
        return Err(V2ParseError::Malformed);
    }
    if fields[0] != "v2" {
        let b = fields[0].as_bytes();
        if b.len() >= 2 && b[0] == b'v' && b[1..].iter().all(u8::is_ascii_digit) {
            return Err(V2ParseError::Reject(V2Reason::UnsupportedSchema));
        }
        return Err(V2ParseError::Malformed);
    }
    let mut st = V2State::defaults();
    st.intensity = V2_DEFAULTS.intensity;
    st.speed_pct = V2_DEFAULTS.speed_pct;
    st.signature = fields[..12]
        .iter()
        .fold(2166136261_u32, |hash, field| {
            field
                .bytes()
                .chain([b'|'])
                .fold(hash, |h, b| (h ^ u32::from(b)).wrapping_mul(16777619))
        })
        .max(1);
    st.priority = V2_DEFAULTS.priority;
    st.cooldown_ms = 0;
    st.transition = TransitionState {
        enter: V2_DEFAULTS.transition.enter,
        exit: V2_DEFAULTS.transition.exit,
        restore_previous: V2_DEFAULTS.transition.restore_previous,
    };

    for (idx, field) in [1usize, 2].iter().enumerate() {
        let s = fields[*field];
        if s == "-" {
            continue;
        }
        if s == "no_reaction" {
            st.no_reaction = true;
            continue;
        }
        let list = if idx == 0 {
            V2_EMOTION_TOKENS
        } else {
            V2_ACTION_TOKENS
        };
        let id = token_id(list, s).ok_or(V2ParseError::Reject(V2Reason::UnknownToken))?;
        if idx == 0 {
            st.emotion = Some(id);
        } else {
            st.action = Some(id);
        }
    }

    st.intensity = if fields[3] == "-" {
        V2_DEFAULTS.intensity
    } else {
        let n = parse_dec(fields[3]).ok_or(V2ParseError::Malformed)?;
        if n > 100 {
            return Err(V2ParseError::Malformed);
        }
        n as u8
    };
    if fields[4] == "-" {
        st.duration_ms = 0;
    } else {
        let n = parse_dec(fields[4]).ok_or(V2ParseError::Malformed)?;
        if n > 600_000 {
            return Err(V2ParseError::Reject(V2Reason::LimitExceeded));
        }
        st.duration_ms = if n == 0 {
            0
        } else {
            n.clamp(100, 600_000) as u32
        };
    }
    st.speed_pct = if fields[5] == "-" {
        V2_DEFAULTS.speed_pct
    } else {
        let n = parse_dec(fields[5]).ok_or(V2ParseError::Malformed)?;
        if !(25..=200).contains(&n) {
            return Err(V2ParseError::Malformed);
        }
        n as u16
    };

    if fields[6] != "-" {
        let inner = fields[6]
            .strip_prefix("look:")
            .ok_or(V2ParseError::Malformed)?;
        if inner != "-" {
            let items = split_fixed::<6>(inner, b',')?;
            let lists: [&[&str]; 6] = [
                V2_HAT_TOKENS,
                V2_GLASSES_TOKENS,
                V2_ITEM_TOKENS,
                V2_FUR_TOKENS,
                V2_BUILD_TOKENS,
                V2_TAIL_STYLE_TOKENS,
            ];
            for i in 0..6 {
                if items[i] == "-" {
                    st.look[i] = None;
                } else {
                    st.look[i] = Some(
                        token_id(lists[i], items[i])
                            .ok_or(V2ParseError::Reject(V2Reason::UnknownToken))?,
                    );
                }
            }
        }
    }
    if fields[7] != "-" {
        let inner = fields[7]
            .strip_prefix("face:")
            .ok_or(V2ParseError::Malformed)?;
        if inner != "-" {
            let items = split_fixed::<5>(inner, b',')?;
            let lists: [&[&str]; 5] = [
                V2_FACE_EYES_TOKENS,
                V2_FACE_MOUTH_TOKENS,
                V2_FACE_EARS_TOKENS,
                V2_FACE_GAZE_TOKENS,
                V2_FACE_BROWS_TOKENS,
            ];
            for i in 0..5 {
                if items[i] == "-" {
                    st.face[i] = None;
                } else {
                    st.face[i] = Some(
                        token_id(lists[i], items[i])
                            .ok_or(V2ParseError::Reject(V2Reason::UnknownToken))?,
                    );
                }
            }
        }
    }
    if fields[8] != "-" {
        let inner = fields[8]
            .strip_prefix("tracks:")
            .ok_or(V2ParseError::Malformed)?;
        if inner != "-" {
            let mut count = 0usize;
            for track_s in inner.split([';', ',']) {
                if count >= 8 {
                    return Err(V2ParseError::Reject(V2Reason::LimitExceeded));
                }
                let parts = split_fixed::<7>(track_s, b':')?;
                if parts[0] == "-" || parts[1] == "-" {
                    return Err(V2ParseError::Malformed);
                }
                let target = parse_track_token(V2_TARGET_TOKENS, parts[0])?;
                let motion = parse_track_token(V2_MOTION_TOKENS, parts[1])?;
                if motion_index(target, motion).is_none() {
                    return Err(V2ParseError::Reject(V2Reason::UnknownToken));
                }
                let repeat = if parts[2] == "-" {
                    1u8
                } else {
                    let v = parse_dec(parts[2]).ok_or(V2ParseError::Malformed)?;
                    if v == 0 {
                        return Err(V2ParseError::Malformed);
                    }
                    if v > 8 {
                        return Err(V2ParseError::Reject(V2Reason::LimitExceeded));
                    }
                    v as u8
                };
                let speed_pct = if parts[3] == "-" {
                    100u16
                } else {
                    let v = parse_dec(parts[3]).ok_or(V2ParseError::Malformed)?;
                    if !(25..=200).contains(&v) {
                        return Err(V2ParseError::Malformed);
                    }
                    v as u16
                };
                let intensity = if parts[4] == "-" {
                    50u8
                } else {
                    let v = parse_dec(parts[4]).ok_or(V2ParseError::Malformed)?;
                    if v > 100 {
                        return Err(V2ParseError::Malformed);
                    }
                    v as u8
                };
                let delay_ms = if parts[5] == "-" {
                    0u32
                } else {
                    let v = parse_dec(parts[5]).ok_or(V2ParseError::Malformed)?;
                    if v > 10_000 {
                        return Err(V2ParseError::Reject(V2Reason::LimitExceeded));
                    }
                    v as u32
                };
                let duration_ms = if parts[6] == "-" {
                    0u32
                } else {
                    let v = parse_dec(parts[6]).ok_or(V2ParseError::Malformed)?;
                    if v > 600_000 {
                        return Err(V2ParseError::Reject(V2Reason::LimitExceeded));
                    }
                    v as u32
                };
                st.tracks[count] = TrackState {
                    target,
                    motion,
                    repeat,
                    speed_pct,
                    intensity,
                    delay_ms,
                    duration_ms,
                };
                count += 1;
            }
            st.track_count = count as u8;
        }
    }
    if fields[9] != "-" {
        let (tag, inner) = fields[9].split_once(':').ok_or(V2ParseError::Malformed)?;
        let hex = match tag {
            "bubble" => false,
            "bubblehex" => true,
            _ => return Err(V2ParseError::Malformed),
        };
        if inner != "-" {
            let parts = split_fixed::<6>(inner, b',')?;
            if parts[0] != "-" && parts[0] != "none" {
                let kind = token_id(V2_BUBBLE_TYPE_TOKENS, parts[0])
                    .ok_or(V2ParseError::Reject(V2Reason::UnknownToken))?;
                let style_s = if parts[1] == "-" { "pixel" } else { parts[1] };
                let style = token_id(V2_BUBBLE_STYLE_TOKENS, style_s)
                    .ok_or(V2ParseError::Reject(V2Reason::UnknownToken))?;
                let icon_s = if parts[2] == "-" { "none" } else { parts[2] };
                let icon = token_id(V2_BUBBLE_ICON_TOKENS, icon_s)
                    .ok_or(V2ParseError::Reject(V2Reason::UnknownToken))?;
                let text = parse_text_token::<24>(parts[3], hex)?;
                let value = parse_text_token::<16>(parts[4], hex)?;
                let secondary = parse_text_token::<16>(parts[5], hex)?;
                st.bubble = BubbleState {
                    kind,
                    style,
                    icon,
                    text,
                    value,
                    secondary,
                };
                st.bubble_set = true;
            }
        }
    }
    if fields[10] != "-" {
        let inner = fields[10]
            .strip_prefix("effects:")
            .ok_or(V2ParseError::Malformed)?;
        if inner != "-" {
            let mut count = 0usize;
            for eff_s in inner.split(';') {
                if count >= 4 {
                    return Err(V2ParseError::Reject(V2Reason::LimitExceeded));
                }
                let parts = split_fixed::<3>(eff_s, b':')?;
                if parts[0] == "-" || parts[0] == "none" {
                    return Err(V2ParseError::Malformed);
                }
                let kind = token_id(V2_EFFECT_TOKENS, parts[0])
                    .ok_or(V2ParseError::Reject(V2Reason::UnknownToken))?;
                let intensity = if parts[1] == "-" {
                    50u8
                } else {
                    let v = parse_dec(parts[1]).ok_or(V2ParseError::Malformed)?;
                    if v > 100 {
                        return Err(V2ParseError::Malformed);
                    }
                    v as u8
                };
                let duration_ms = if parts[2] == "-" {
                    1000u32
                } else {
                    let v = parse_dec(parts[2]).ok_or(V2ParseError::Malformed)?;
                    if !(100..=600_000).contains(&v) {
                        return Err(V2ParseError::Reject(V2Reason::LimitExceeded));
                    }
                    v as u32
                };
                if (0..count).any(|i| st.effects[i].kind == kind) {
                    return Err(V2ParseError::Malformed);
                }
                st.effects[count] = EffectState {
                    kind,
                    intensity,
                    duration_ms,
                };
                count += 1;
            }
            st.effect_count = count as u8;
        }
    }
    if fields[11] != "-" {
        let inner = fields[11]
            .strip_prefix("transition:")
            .ok_or(V2ParseError::Malformed)?;
        let parts = split_fixed::<3>(inner, b',')?;
        let enter = if parts[0] == "-" {
            V2_DEFAULTS.transition.enter
        } else {
            token_id(V2_TRANSITION_TOKENS, parts[0])
                .ok_or(V2ParseError::Reject(V2Reason::UnknownToken))?
        };
        let exit = if parts[1] == "-" {
            V2_DEFAULTS.transition.exit
        } else {
            token_id(V2_TRANSITION_TOKENS, parts[1])
                .ok_or(V2ParseError::Reject(V2Reason::UnknownToken))?
        };
        let restore_previous = if parts[2] == "-" {
            V2_DEFAULTS.transition.restore_previous
        } else {
            match parts[2] {
                "true" | "1" => true,
                "false" | "0" => false,
                _ => return Err(V2ParseError::Malformed),
            }
        };
        st.transition = TransitionState {
            enter,
            exit,
            restore_previous,
        };
        st.transition_set = true;
    }
    if fields[12] != "-" {
        let n = parse_dec(fields[12]).ok_or(V2ParseError::Malformed)?;
        if n > 1000 {
            return Err(V2ParseError::Malformed);
        }
        st.priority = n as u16;
    }
    if fields[13] != "-" {
        let n = parse_dec(fields[13]).ok_or(V2ParseError::Malformed)?;
        if n > 600_000 {
            return Err(V2ParseError::Reject(V2Reason::LimitExceeded));
        }
        st.cooldown_ms = n as u32;
    }

    if st.no_reaction {
        st.animation = V2_DEFAULT_ANIMATION;
    } else {
        let emotion = st.emotion.unwrap_or(V2_DEFAULTS.emotion);
        let action = st.action.unwrap_or(V2_DEFAULTS.action);
        st.animation = v2_resolve_animation(emotion, action);
    }
    Ok(st)
}
