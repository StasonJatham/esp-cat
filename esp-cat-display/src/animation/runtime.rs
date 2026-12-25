use super::*;
use crate::pet::art::*;
use crate::pet::reaction::expression;

const NONE_TRANSITION: &str = "none";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Composition {
    pub gesture: Option<crate::pet::Gesture>,
    pub idle_scene: Option<crate::pet::IdleScene>,
    pub animation: u8,
    pub emotion: u8,
    pub action: u8,
    pub expression: u8,
    pub expression_strength: u8,
    pub look: V2Look,
    pub face: V2Face,
    pub intensity: u8,
    pub speed_pct: u16,
    pub elapsed_ms: u32,
    pub duration_ms: u32,
    pub transition_progress: u8,
    pub transition_enter: u8,
    pub transition_exit: u8,
    pub restore_previous: bool,
    pub channel_mask: u64,
    pub values: [i16; CHANNEL_COUNT],
    pub bubble: BubbleState,
    pub effects: [EffectState; 4],
    pub effect_count: u8,
    pub props: u16,
}

impl Composition {
    pub fn base() -> Self {
        let mut values = [0i16; CHANNEL_COUNT];
        for (i, v) in values.iter_mut().enumerate() {
            *v = channel_rest(i as u8);
        }
        let expr_id = token_id(V2_EXPRESSION_TOKENS, "neutral").unwrap_or(0);
        Self {
            gesture: None,
            idle_scene: None,
            animation: V2_DEFAULT_ANIMATION,
            emotion: V2_DEFAULTS.emotion,
            action: V2_DEFAULTS.action,
            expression: expr_id,
            expression_strength: V2_DEFAULTS.intensity,
            look: V2_DEFAULTS.look,
            face: V2_DEFAULTS.face,
            intensity: V2_DEFAULTS.intensity,
            speed_pct: V2_DEFAULTS.speed_pct,
            elapsed_ms: 0,
            duration_ms: 0,
            transition_progress: 0,
            transition_enter: V2_DEFAULTS.transition.enter,
            transition_exit: V2_DEFAULTS.transition.exit,
            restore_previous: V2_DEFAULTS.transition.restore_previous,
            channel_mask: 0,
            values,
            bubble: BubbleState::none(),
            effects: [EffectState::empty(); 4],
            effect_count: 0,
            props: 0,
        }
    }
    pub fn channel_present(&self, ch: u8) -> bool {
        ch < 64 && (self.channel_mask & (1u64 << ch)) != 0
    }
    pub fn channel_value(&self, ch: u8) -> Option<i16> {
        if self.channel_present(ch) {
            self.values.get(ch as usize).copied()
        } else {
            None
        }
    }
    pub fn channel_token(&self, ch: u8) -> Option<&'static str> {
        let list = token_channel_list(ch)?;
        let id = self.channel_value(ch)?;
        if id < 0 || id as usize >= list.len() {
            return None;
        }
        Some(list[id as usize])
    }
    pub fn animation_name(&self) -> &'static str {
        animation_name(self.animation)
    }
    pub fn bubble_text(&self) -> &str {
        self.bubble.text.as_str()
    }
    pub fn look_hat(&self) -> &'static str {
        token_str(V2_HAT_TOKENS, self.look.hat)
    }
    pub fn look_glasses(&self) -> &'static str {
        token_str(V2_GLASSES_TOKENS, self.look.glasses)
    }
    pub fn look_item(&self) -> &'static str {
        token_str(V2_ITEM_TOKENS, self.look.mouth_item)
    }
    pub fn face_eyes(&self) -> &'static str {
        token_str(V2_FACE_EYES_TOKENS, self.face.eyes)
    }
    pub fn face_mouth(&self) -> &'static str {
        token_str(V2_FACE_MOUTH_TOKENS, self.face.mouth)
    }
    pub fn face_ears(&self) -> &'static str {
        token_str(V2_FACE_EARS_TOKENS, self.face.ears)
    }
    pub fn face_gaze(&self) -> &'static str {
        token_str(V2_FACE_GAZE_TOKENS, self.face.gaze)
    }
    pub fn emotion_token(&self) -> &'static str {
        token_str(V2_EMOTION_TOKENS, self.emotion)
    }
    pub fn action_token(&self) -> &'static str {
        token_str(V2_ACTION_TOKENS, self.action)
    }
    pub fn expression_token(&self) -> &'static str {
        token_str(V2_EXPRESSION_TOKENS, self.expression)
    }
    pub fn effect_kind(&self, index: usize) -> Option<&'static str> {
        if index < self.effect_count as usize {
            Some(token_str(V2_EFFECT_TOKENS, self.effects[index].kind))
        } else {
            None
        }
    }
    pub fn prop_token(&self, index: u8) -> &'static str {
        token_str(V2_PROP_TOKENS, index)
    }
    fn set_channel(&mut self, ch: u8, value: i16) {
        if (ch as usize) < CHANNEL_COUNT {
            self.values[ch as usize] = value;
            self.channel_mask |= 1u64 << ch;
        }
    }
    fn set_numeric(&mut self, ch: u8, value: i64) {
        let v = value.clamp(-32768, 32767) as i16;
        self.set_channel(ch, v);
    }
    fn numeric(&self, ch: u8) -> i64 {
        if self.channel_present(ch) {
            self.values[ch as usize] as i64
        } else {
            channel_rest(ch) as i64
        }
    }
    pub fn apply_pose(&self, pose: &mut Pose) {
        if let Some(name) = V2_EXPRESSION_TOKENS.get(self.expression as usize)
            && let Some(e) = expression(name)
        {
            pose.eyes = e.eyes;
            pose.look.mouth = e.mouth;
            pose.look.ears = e.ears;
            pose.look.outline = e.outline;
        }
        pose.eyes =
            Eyes::parse(token_str(V2_FACE_EYES_TOKENS, self.face.eyes)).unwrap_or(pose.eyes);
        pose.look.mouth = Mouth::parse(token_str(V2_FACE_MOUTH_TOKENS, self.face.mouth))
            .unwrap_or(pose.look.mouth);
        let ear_s = token_str(V2_FACE_EARS_TOKENS, self.face.ears);
        pose.look.ears = match ear_s {
            "upright" => Ears::Tufted,
            s => Ears::parse(s).unwrap_or(pose.look.ears),
        };
        let (gx, gy) = match token_str(V2_FACE_GAZE_TOKENS, self.face.gaze) {
            "left" => (-2, 0),
            "right" => (2, 0),
            "up" => (0, -1),
            "down" => (0, 1),
            "up_left" => (-2, -1),
            "up_right" => (2, -1),
            "down_left" => (-2, 1),
            "down_right" => (2, 1),
            _ => (0, 0),
        };
        pose.gaze = gx;
        pose.gaze_y = gy;
        pose.look.hat =
            Hat::parse(token_str(V2_HAT_TOKENS, self.look.hat)).unwrap_or(pose.look.hat);
        pose.look.glasses = Glasses::parse(token_str(V2_GLASSES_TOKENS, self.look.glasses))
            .unwrap_or(pose.look.glasses);
        pose.look.item =
            Item::parse(token_str(V2_ITEM_TOKENS, self.look.mouth_item)).unwrap_or(pose.look.item);
        pose.look.fur =
            Fur::parse(token_str(V2_FUR_TOKENS, self.look.fur)).unwrap_or(pose.look.fur);
        pose.look.build =
            Build::parse(token_str(V2_BUILD_TOKENS, self.look.build)).unwrap_or(pose.look.build);
        pose.look.tail = TailStyle::parse(token_str(V2_TAIL_STYLE_TOKENS, self.look.tail))
            .unwrap_or(pose.look.tail);
        if let Some(v) = self.channel_value(1) {
            pose.x += v as i32;
        }
        if let Some(v) = self.channel_value(2) {
            pose.y += v as i32;
        }
        if let Some(v) = self.channel_value(3) {
            pose.y -= (v as i32) / 2;
        }
        let n = |i| i32::from(self.channel_value(i).unwrap_or_default());
        pose.head_dx += n(4) / 2 + n(5) / 2 + n(6);
        pose.head_dy += n(7);
        pose.intensity = self.intensity;
        let lift = |i| match self.channel_token(i) {
            Some("up" | "wave") => 3,
            Some("tap" | "reach" | "hold") => 1,
            _ => 0,
        };
        pose.paw_l = lift(8);
        pose.paw_r = lift(9);
        let leg = |i| {
            i32::from(matches!(
                self.channel_token(i),
                Some("step" | "walk" | "tuck")
            ))
        };
        pose.leg_l = leg(10);
        pose.leg_r = leg(11);
        let ear = |i| match self.channel_token(i) {
            Some("fold") => 1,
            Some("perk" | "twitch" | "upright") => -1,
            _ => 0,
        };
        pose.ear_l = ear(28);
        pose.ear_r = ear(29);
        if let Some(m) = self.channel_token(16).and_then(Marking::parse) {
            pose.markings = m;
        }
        let brow = self
            .channel_token(24)
            .unwrap_or_else(|| token_str(V2_FACE_BROWS_TOKENS, self.face.brows));
        pose.brow = match brow {
            "furrowed" => Brow::Angry,
            "soft" => Brow::Sad,
            _ => Brow::parse(brow).unwrap_or(pose.brow),
        };
        if let Some(item) = self.channel_token(35).and_then(Item::parse) {
            pose.paw_item_l = item;
        }
        if let Some(item) = self.channel_token(36).and_then(Item::parse) {
            pose.paw_item_r = item;
        }
        if let Some(tok) = self.channel_token(8) {
            match tok {
                "hold" | "reach" => pose.look.arms = Arms::Hold,
                "down" => pose.look.arms = Arms::Down,
                _ => {}
            }
        }
        if let Some(tok) = self.channel_token(9) {
            match tok {
                "wave" | "up" | "tap" => pose.look.arms = Arms::Wave,
                "hold" | "reach" => pose.look.arms = Arms::Hold,
                "down" => pose.look.arms = Arms::Down,
                _ => {}
            }
        }
        if let Some(tok) = self.channel_token(12) {
            pose.tail = match tok {
                "left" => -2,
                "right" => 2,
                "up" => 1,
                "down" => -1,
                _ => 0,
            };
        }
        if let Some(v) = self.channel_value(13) {
            pose.tail_curl = i32::from(v);
        }
        if let Some(tok) = self.channel_token(14) {
            pose.tail = match tok {
                "swish" => 2,
                "flick" => 3,
                "twitch" => 1,
                "wag" => {
                    if pose.tail == 0 {
                        1
                    } else {
                        -pose.tail
                    }
                }
                _ => pose.tail,
            };
        }
        if let Some(tok) = self.channel_token(15) {
            pose.look.fur = Fur::parse(tok).unwrap_or(pose.look.fur);
        }
        if let Some(v) = self.channel_value(17) {
            if v >= 3 {
                pose.look.build = Build::Fluffy;
            } else if v <= 1 {
                pose.look.build = Build::Slim;
            }
        }
        if let Some(tok) = self.channel_token(18) {
            pose.look.build = Build::parse(tok).unwrap_or(pose.look.build);
        }
        if let Some(tok) = self.channel_token(19) {
            pose.eyes = Eyes::parse(tok).unwrap_or(pose.eyes);
        }
        if let Some(v) = self.channel_value(20) {
            if v == 0 {
                pose.eyes = Eyes::Closed;
            } else if v == 1 && !matches!(pose.eyes, Eyes::Closed | Eyes::Happy) {
                pose.eyes = Eyes::Half;
            }
        }
        if let Some(tok) = self.channel_token(21) {
            let (gx, gy) = match tok {
                "left" => (-2, 0),
                "right" => (2, 0),
                "up" => (0, -1),
                "down" => (0, 1),
                "up_left" => (-2, -1),
                "up_right" => (2, -1),
                "down_left" => (-2, 1),
                "down_right" => (2, 1),
                _ => (0, 0),
            };
            pose.gaze = gx;
            pose.gaze_y = gy;
        }
        if let Some(v) = self.channel_value(22) {
            pose.gaze = v as i32;
        }
        if let Some(v) = self.channel_value(23) {
            pose.gaze_y = v as i32;
        }
        if let Some(tok) = self.channel_token(25) {
            pose.look.mouth = Mouth::parse(tok).unwrap_or(pose.look.mouth);
        }
        if let Some(v) = self.channel_value(26) {
            pose.mouth = v as i32;
        }
        if let Some(tok) = self.channel_token(27) {
            pose.look.ears = match tok {
                "upright" => Ears::Tufted,
                s => Ears::parse(s).unwrap_or(pose.look.ears),
            };
        }
        if let Some(tok) = self.channel_token(31) {
            pose.look.hat = Hat::parse(tok).unwrap_or(pose.look.hat);
        }
        if let Some(tok) = self.channel_token(32) {
            pose.look.glasses = Glasses::parse(tok).unwrap_or(pose.look.glasses);
        }
        if let Some(tok) = self.channel_token(33) {
            pose.look.neck = if tok == "scarf" {
                Neck::Scarf
            } else {
                Neck::None
            };
        }
        if let Some(tok) = self.channel_token(34) {
            pose.look.item = Item::parse(tok).unwrap_or(pose.look.item);
        }
        if let Some(tok) = self.channel_token(37) {
            pose.prop = match tok {
                "laptop" => Prop::Laptop,
                "bowl" => Prop::Bowl,
                "coins" => Prop::Coins,
                "hearts" => Prop::Hearts,
                "butterfly" => Prop::Butterfly,
                "door" => Prop::Door,
                _ => Prop::None,
            };
        }
        if self.props != 0 {
            for (i, tok) in V2_PROP_TOKENS.iter().enumerate() {
                if i < 16 && (self.props & (1u16 << i)) != 0 {
                    pose.prop = match *tok {
                        "laptop" => Prop::Laptop,
                        "bowl" => Prop::Bowl,
                        "coins" => Prop::Coins,
                        "hearts" => Prop::Hearts,
                        "butterfly" => Prop::Butterfly,
                        "door" => Prop::Door,
                        _ => pose.prop,
                    };
                }
            }
        }
        if self.action_token() == "eat"
            && let Some(meal) = Dish::parse(self.channel_token(34).unwrap_or(self.look_item()))
        {
            let time = self.elapsed_ms.saturating_mul(u32::from(self.speed_pct)) / 100;
            meal.serve(pose, ((time / 190 % 11 + 6) % 16) as usize);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct V2ActiveView {
    pub state: V2State,
    pub animation: u8,
    pub started: u64,
    pub duration_ms: u32,
    pub until: u64,
    pub intensity: u8,
    pub speed_pct: u16,
    pub priority: u16,
    pub previous: Composition,
    pub previous_set: bool,
}

fn scaled_ms(ms: u64, speed_pct: u16) -> u64 {
    let sp = speed_pct.max(1) as u64;
    (ms.saturating_mul(100).saturating_add(sp / 2)) / sp
}

fn intensity_time_ms(ms: u64, intensity: u8) -> u64 {
    let pct = 120u64.saturating_sub((intensity as u64).saturating_mul(40) / 100);
    (ms.saturating_mul(pct).saturating_add(50)) / 100
}

fn node_total(nodes: &[V2Node], idx: u16, intensity: u8, force: bool) -> u64 {
    let Some(node) = nodes.get(idx as usize) else {
        return 0;
    };
    let eff = force || node.intensity;
    let delay = scaled_ms(node.delay_ms as u64, node.speed_pct);
    let repeat = node.repeat.max(1) as u64;
    match node.kind {
        0 => {
            let mut unit = scaled_ms(node.duration_ms as u64, node.speed_pct);
            if eff {
                unit = intensity_time_ms(unit, intensity);
            }
            delay.saturating_add(repeat.saturating_mul(unit))
        }
        1 | 2 => {
            let mut inner = 0u64;
            for i in 0..node.count as usize {
                let child = node.first.saturating_add(i as u16);
                let t = node_total(nodes, child, intensity, eff);
                if node.kind == 1 {
                    inner = inner.max(t);
                } else {
                    inner = inner.saturating_add(t);
                }
            }
            let eff_inner = scaled_ms(inner, node.speed_pct);
            delay.saturating_add(repeat.saturating_mul(eff_inner))
        }
        _ => 0,
    }
}

fn rounded_ratio(value: i64, divisor: i64) -> i64 {
    value.saturating_add(value.signum() * (divisor / 2)) / divisor
}

fn eval_node(
    nodes: &[V2Node],
    idx: u16,
    t_ms: u64,
    intensity: u8,
    force: bool,
    comp: &mut Composition,
) {
    let Some(node) = nodes.get(idx as usize) else {
        return;
    };
    let eff = force || node.intensity;
    let delay = scaled_ms(node.delay_ms as u64, node.speed_pct);
    if t_ms < delay {
        return;
    }
    let t = t_ms - delay;
    let repeat = node.repeat.max(1) as u64;
    match node.kind {
        0 => {
            let mut unit = scaled_ms(node.duration_ms as u64, node.speed_pct);
            if eff {
                unit = intensity_time_ms(unit, intensity);
            }
            if unit == 0 || t >= repeat.saturating_mul(unit) {
                return;
            }
            let within = t % unit;
            let mut value: i64 = if node.has_to {
                let delta = node.to as i64 - node.value as i64;
                rounded_ratio(
                    i64::from(node.value) * unit as i64 + delta * within as i64,
                    unit as i64,
                )
            } else {
                node.value as i64
            };
            let is_token = channel_is_token(node.channel);
            if eff && !is_token {
                let rest = channel_rest(node.channel) as i64;
                value = rest + rounded_ratio((value - rest).saturating_mul(intensity as i64), 100);
            }
            if !is_token && node.transition_ms > 0 && within < node.transition_ms as u64 {
                let rest = channel_rest(node.channel) as i64;
                value = rest
                    + rounded_ratio(
                        (value - rest).saturating_mul(within as i64),
                        node.transition_ms as i64,
                    );
            }
            if is_token {
                comp.set_channel(node.channel, value.clamp(0, 32767) as i16);
            } else {
                comp.set_numeric(node.channel, value);
            }
        }
        1 | 2 => {
            let mut inner = 0u64;
            for i in 0..node.count as usize {
                let child = node.first.saturating_add(i as u16);
                let ct = node_total(nodes, child, intensity, eff);
                if node.kind == 1 {
                    inner = inner.max(ct);
                } else {
                    inner = inner.saturating_add(ct);
                }
            }
            let eff_inner = scaled_ms(inner, node.speed_pct);
            if eff_inner == 0 || t >= repeat.saturating_mul(eff_inner) {
                return;
            }
            let within = t % eff_inner;
            let inner_time = (within.saturating_mul(node.speed_pct.max(1) as u64) / 100)
                .min(inner.saturating_sub(1));
            if node.kind == 1 {
                for i in 0..node.count as usize {
                    let child = node.first.saturating_add(i as u16);
                    eval_node(nodes, child, inner_time, intensity, eff, comp);
                }
            } else {
                let mut remaining = inner_time;
                for i in 0..node.count as usize {
                    let child = node.first.saturating_add(i as u16);
                    let ct = node_total(nodes, child, intensity, eff);
                    if remaining < ct {
                        eval_node(nodes, child, remaining, intensity, eff, comp);
                        break;
                    }
                    remaining = remaining.saturating_sub(ct);
                }
            }
        }
        _ => {}
    }
}

fn blend(a: &Composition, b: &Composition, pct: u8) -> Composition {
    let mut out = *b;
    let p = pct.min(100) as i64;
    for ch in 0..CHANNEL_COUNT as u8 {
        let bit = 1u64 << ch;
        if (a.channel_mask & bit) == 0 && (b.channel_mask & bit) == 0 {
            continue;
        }
        if channel_is_token(ch) {
            if p < 50 && (a.channel_mask & bit) != 0 {
                out.values[ch as usize] = a.values[ch as usize];
            }
        } else {
            let av = a.numeric(ch);
            let bv = b.numeric(ch);
            let v = rounded_ratio(av * (100 - p) + bv * p, 100);
            out.values[ch as usize] = v.clamp(-32768, 32767) as i16;
        }
        out.channel_mask |= bit;
    }
    out.transition_progress = pct;
    out
}

fn bubble_from_def(def: &V2BubbleDef) -> BubbleState {
    BubbleState {
        kind: def.kind,
        style: def.style,
        icon: def.icon,
        text: BoundedText::try_from_str(def.text).unwrap_or(BoundedText::empty()),
        value: BoundedText::try_from_str(def.value).unwrap_or(BoundedText::empty()),
        secondary: BoundedText::try_from_str(def.secondary).unwrap_or(BoundedText::empty()),
    }
}

fn transition_is_none(id: u8) -> bool {
    token_str(V2_TRANSITION_TOKENS, id) == NONE_TRANSITION
}

pub fn evaluate(active: &V2ActiveView, now: u64) -> Composition {
    let mut comp = Composition::base();
    let Some(anim) = V2_ANIMATIONS.get(active.animation as usize) else {
        return comp;
    };
    let elapsed = now
        .saturating_sub(active.started)
        .min(active.duration_ms as u64) as u32;
    let st = &active.state;
    comp.animation = active.animation;
    comp.emotion = st.emotion.unwrap_or(anim.emotion);
    comp.action = st.action.unwrap_or(anim.action);
    comp.expression = anim.expression;
    comp.expression_strength = active.intensity;
    comp.look = anim.look;
    let look_fields = [0usize, 1, 2, 3, 4, 5];
    for i in look_fields {
        if let Some(v) = st.look[i] {
            match i {
                0 => comp.look.hat = v,
                1 => comp.look.glasses = v,
                2 => comp.look.mouth_item = v,
                3 => comp.look.fur = v,
                4 => comp.look.build = v,
                5 => comp.look.tail = v,
                _ => {}
            }
        }
    }
    comp.face = anim.face;
    for i in 0..5usize {
        if let Some(v) = st.face[i] {
            match i {
                0 => comp.face.eyes = v,
                1 => comp.face.mouth = v,
                2 => comp.face.ears = v,
                3 => comp.face.gaze = v,
                4 => comp.face.brows = v,
                _ => {}
            }
        }
    }
    comp.intensity = active.intensity;
    comp.speed_pct = active.speed_pct;
    comp.elapsed_ms = elapsed;
    comp.duration_ms = active.duration_ms;
    comp.restore_previous = if st.transition_set {
        st.transition.restore_previous
    } else {
        anim.restore
    };
    comp.transition_enter = if st.transition_set {
        st.transition.enter
    } else {
        V2_DEFAULTS.transition.enter
    };
    comp.transition_exit = if st.transition_set {
        st.transition.exit
    } else {
        V2_DEFAULTS.transition.exit
    };
    for &p in anim.props {
        if p < 16 {
            comp.props |= 1u16 << p;
        }
    }
    if st.effect_count > 0 {
        comp.effect_count = st.effect_count;
        for i in 0..st.effect_count as usize {
            comp.effects[i] = st.effects[i];
        }
    } else {
        comp.effect_count = anim.effects.len().min(4) as u8;
        for (i, e) in anim.effects.iter().take(4).enumerate() {
            comp.effects[i] = EffectState {
                kind: e.kind,
                intensity: e.intensity,
                duration_ms: e.duration_ms,
            };
        }
    }
    if st.bubble_set {
        comp.bubble = st.bubble;
    } else {
        comp.bubble = bubble_from_def(&anim.bubble);
    }

    let timeline_ms = (elapsed as u64) * (active.speed_pct as u64) / 100;
    if timeline_ms >= (anim.start_ms as u64) {
        let mut anim_t = timeline_ms - (anim.start_ms as u64);
        let total = node_total(V2_NODES, anim.root, active.intensity, false);
        if anim.loop_anim && total > 0 {
            anim_t %= total;
        }
        if anim_t <= total || anim.loop_anim {
            eval_node(
                V2_NODES,
                anim.root,
                anim_t,
                active.intensity,
                false,
                &mut comp,
            );
        }
    }
    for i in 0..st.track_count as usize {
        let tr = st.tracks[i];
        let Some(midx) = motion_index(tr.target, tr.motion) else {
            continue;
        };
        let Some(motion) = V2_MOTIONS.get(midx as usize) else {
            continue;
        };
        let delay = tr.delay_ms as u64;
        if timeline_ms < delay {
            continue;
        }
        let natural = node_total(V2_NODES, motion.root, tr.intensity, true).max(1);
        let base_cycle = if tr.duration_ms > 0 {
            tr.duration_ms as u64
        } else {
            motion.default_duration_ms as u64
        };
        let cycle = intensity_time_ms(scaled_ms(base_cycle, tr.speed_pct), tr.intensity).max(1);
        let repeat = tr.repeat.max(1) as u64;
        let t = timeline_ms - delay;
        if t >= repeat.saturating_mul(cycle) {
            continue;
        }
        let phase = t % cycle;
        let tpl_time = phase.saturating_mul(natural) / cycle;
        eval_node(
            V2_NODES,
            motion.root,
            tpl_time,
            tr.intensity,
            true,
            &mut comp,
        );
    }

    let trans_ms = anim.transition_ms as u64;
    if trans_ms > 0 {
        if (elapsed as u64) < trans_ms && !transition_is_none(comp.transition_enter) {
            let pct = ((elapsed as u64) * 100 / trans_ms).min(100) as u8;
            comp = blend(&active.previous, &comp, pct);
        } else if (active.duration_ms as u64) > (elapsed as u64) {
            let remaining = (active.duration_ms as u64) - (elapsed as u64);
            if remaining < trans_ms && !transition_is_none(comp.transition_exit) {
                let pct = ((trans_ms - remaining) * 100 / trans_ms).min(100) as u8;
                let target = if comp.restore_previous && active.previous_set {
                    active.previous
                } else {
                    Composition::base()
                };
                comp = blend(&comp, &target, pct);
            }
        }
    }
    comp
}

impl V2State {
    pub(crate) fn conflicting_grip(&self) -> bool {
        let Some(anim) = V2_ANIMATIONS.get(usize::from(self.animation)) else {
            return false;
        };
        token_str(V2_ACTION_TOKENS, self.action.unwrap_or(anim.action)) == "eat"
            && Dish::parse(token_str(
                V2_ITEM_TOKENS,
                self.look[2].unwrap_or(anim.look.mouth_item),
            ))
            .is_some_and(Dish::held)
            && self
                .tracks
                .iter()
                .take(usize::from(self.track_count))
                .any(|track| token_str(V2_TARGET_TOKENS, track.target) == "item_paw_right")
    }
}
