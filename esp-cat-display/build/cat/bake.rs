use super::*;

pub(super) fn look_field(l: Look, idx: usize) -> &'static str {
    match idx {
        0 => l.hat.as_str(),
        1 => l.glasses.as_str(),
        2 => l.item.as_str(),
        3 => l.fur.as_str(),
        4 => l.build.as_str(),
        _ => l.tail.as_str(),
    }
}

pub fn bake_pose(model: &Model, id: pet::Id, f: usize) -> Option<pet::art::Pose> {
    let clip = model.reaction_clips.iter().find(|c| c.id == id)?;
    let frame = f % 4;
    let mut pose = match clip.base {
        Base::Catalog => id.pose(frame),
        Base::Bob => pet::art::bob(frame),
        Base::Sitting => pet::art::sitting(frame),
        Base::Dance => {
            let mut p = pet::art::bob(frame);
            p.x = [19, 20, 21, 20][frame];
            p.tail = frame as i32;
            p
        }
        Base::Bounce => {
            let mut p = pet::art::bob(frame);
            p.y = [3, 0, 2, 1][frame];
            p
        }
        Base::Shiver => {
            let mut p = pet::art::bob(frame);
            p.x = [19, 21, 19, 21][frame];
            p
        }
    };
    pose.eyes = clip.expr.eyes;
    pose.look = CatLook {
        ears: clip.expr.ears,
        head: clip.expr.head,
        mouth: clip.expr.mouth,
        hat: clip.look.hat,
        neck: Neck::None,
        glasses: clip.look.glasses,
        item: clip.look.item,
        build: clip.look.build,
        arms: clip.expr.arms,
        tail: clip.look.tail,
        fur: clip.look.fur,
        outline: clip.expr.outline,
    };
    Some(pose)
}

fn hat_code(v: Hat) -> &'static str {
    match v {
        Hat::None => "Hat::None",
        Hat::Cap => "Hat::Cap",
        Hat::Beanie => "Hat::Beanie",
        Hat::Crown => "Hat::Crown",
        Hat::Party => "Hat::Party",
        Hat::Headset => "Hat::Headset",
        Hat::Chef => "Hat::Chef",
        Hat::Beret => "Hat::Beret",
        Hat::Wizard => "Hat::Wizard",
    }
}
fn glasses_code(v: Glasses) -> &'static str {
    match v {
        Glasses::None => "Glasses::None",
        Glasses::Round => "Glasses::Round",
        Glasses::Shades => "Glasses::Shades",
        Glasses::Nerd => "Glasses::Nerd",
        Glasses::Hearts => "Glasses::Hearts",
        Glasses::Aviator => "Glasses::Aviator",
        Glasses::Monocle => "Glasses::Monocle",
    }
}
fn item_code(v: Item) -> &'static str {
    match v {
        Item::None => "Item::None",
        Item::Cookie => "Item::Cookie",
        Item::Fish => "Item::Fish",
        Item::Straw => "Item::Straw",
        Item::Mug => "Item::Mug",
        Item::Espresso => "Item::Espresso",
        Item::Latte => "Item::Latte",
        Item::Croissant => "Item::Croissant",
        Item::Donut => "Item::Donut",
        Item::Strawberry => "Item::Strawberry",
    }
}
fn fur_code(v: Fur) -> &'static str {
    match v {
        Fur::Orange => "Fur::Orange",
        Fur::Gray => "Fur::Gray",
        Fur::Black => "Fur::Black",
        Fur::Cream => "Fur::Cream",
    }
}
fn build_code(v: Build) -> &'static str {
    match v {
        Build::Slim => "Build::Slim",
        Build::Normal => "Build::Normal",
        Build::Fluffy => "Build::Fluffy",
    }
}
fn tail_code(v: TailStyle) -> &'static str {
    match v {
        TailStyle::Classic => "TailStyle::Classic",
        TailStyle::Fluffy => "TailStyle::Fluffy",
        TailStyle::Short => "TailStyle::Short",
    }
}
fn eyes_code(v: Eyes) -> &'static str {
    match v {
        Eyes::Open => "Eyes::Open",
        Eyes::Half => "Eyes::Half",
        Eyes::Closed => "Eyes::Closed",
        Eyes::Happy => "Eyes::Happy",
        Eyes::Money => "Eyes::Money",
        Eyes::Cold => "Eyes::Cold",
        Eyes::Sad => "Eyes::Sad",
        Eyes::Angry => "Eyes::Angry",
        Eyes::Wide => "Eyes::Wide",
        Eyes::Suspicious => "Eyes::Suspicious",
    }
}
fn mouth_code(v: Mouth) -> &'static str {
    match v {
        Mouth::Neutral => "Mouth::Neutral",
        Mouth::Smile => "Mouth::Smile",
        Mouth::Open => "Mouth::Open",
        Mouth::Chew => "Mouth::Chew",
        Mouth::Sip => "Mouth::Sip",
    }
}
fn arms_code(v: Arms) -> &'static str {
    match v {
        Arms::Down => "Arms::Down",
        Arms::Wave => "Arms::Wave",
        Arms::Hold => "Arms::Hold",
    }
}
fn ears_code(v: Ears) -> &'static str {
    match v {
        Ears::Pointed => "Ears::Pointed",
        Ears::Folded => "Ears::Folded",
        Ears::Tufted => "Ears::Tufted",
    }
}
fn head_code(v: HeadShape) -> &'static str {
    match v {
        HeadShape::Round => "HeadShape::Round",
        HeadShape::Fluffy => "HeadShape::Fluffy",
    }
}
fn outline_code(v: Outline) -> &'static str {
    match v {
        Outline::Normal => "Outline::Normal",
        Outline::Bold => "Outline::Bold",
        Outline::Soft => "Outline::Soft",
    }
}

pub fn emit(model: &Model, dir: &Path) {
    let mut s = String::new();
    s += "pub const EMOTION_TOKENS: &[&str] = &[";
    for e in &model.emotions {
        s += &format!("{:?},", e.token);
    }
    s += "];\n";
    s += "pub const ACTION_TOKENS: &[&str] = &[";
    for a in &model.actions {
        s += &format!("{:?},", a.token);
    }
    s += "];\n";
    let di = model
        .emotions
        .iter()
        .position(|e| e.token == model.default_emotion)
        .unwrap();
    let ai = model
        .actions
        .iter()
        .position(|a| a.token == model.default_action)
        .unwrap();
    s += &format!("const DEFAULT_EMOTION_INDEX: u8 = {di};\n");
    s += &format!("const DEFAULT_ACTION_INDEX: u8 = {ai};\n");
    s += &format!(
        "const DEFAULT_INTENSITY: u8 = {};\n",
        model.default_intensity
    );
    s += &format!(
        "const DEFAULT_DURATION_MS: u32 = {};\n",
        model.default_duration
    );
    s += "#[allow(non_upper_case_globals, reason = \"generated constants preserve the public enum-style API\")]\nimpl Emotion {\n";
    for (i, e) in model.emotions.iter().enumerate() {
        let c = camel(&e.token);
        let u = e.token.to_ascii_uppercase();
        s += &format!("    pub const {c}: Self = Self({i});\n");
        if u != c {
            s += &format!("    pub const {u}: Self = Self({i});\n");
        }
    }
    s += "}\n";
    s += "#[allow(non_upper_case_globals, reason = \"generated constants preserve the public enum-style API\")]\nimpl Action {\n";
    for (i, a) in model.actions.iter().enumerate() {
        let c = camel(&a.token);
        let u = a.token.to_ascii_uppercase();
        s += &format!("    pub const {c}: Self = Self({i});\n");
        if u != c {
            s += &format!("    pub const {u}: Self = Self({i});\n");
        }
    }
    s += "}\n";
    s += "impl Emotion {\n    pub fn parse(s: &str) -> Option<Self> {\n        Some(match s {\n";
    for (i, e) in model.emotions.iter().enumerate() {
        s += &format!("            {:?} => Self({i}),\n", e.token);
    }
    s += "            _ => return None,\n        })\n    }\n    pub fn as_str(self) -> &'static str {\n        EMOTION_TOKENS.get(self.0 as usize).copied().unwrap_or(\"\")\n    }\n}\n";
    s += "impl Action {\n    pub fn parse(s: &str) -> Option<Self> {\n        Some(match s {\n";
    for (i, a) in model.actions.iter().enumerate() {
        s += &format!("            {:?} => Self({i}),\n", a.token);
    }
    s += "            _ => return None,\n        })\n    }\n    pub fn as_str(self) -> &'static str {\n        ACTION_TOKENS.get(self.0 as usize).copied().unwrap_or(\"\")\n    }\n}\n";
    let default_emotion_clip = model
        .emotions
        .iter()
        .find(|e| e.token == model.default_emotion)
        .unwrap()
        .clip;
    s += "fn emotion_clip(e: Emotion) -> Id {\n    match e.0 {\n";
    for (i, e) in model.emotions.iter().enumerate() {
        s += &format!("        {} => Id::{},\n", i, e.clip.name());
    }
    s += &format!(
        "        _ => Id::{},\n    }}\n}}\n",
        default_emotion_clip.name()
    );
    s += "fn action_clip(a: Action) -> Option<Id> {\n    match a.0 {\n";
    for (i, a) in model.actions.iter().enumerate() {
        match a.clip {
            Some(id) => s += &format!("        {} => Some(Id::{}),\n", i, id.name()),
            None => s += &format!("        {} => None,\n", i),
        }
    }
    s += "        _ => None,\n    }\n}\n";
    let mut durations: Vec<(pet::Id, u32)> = Vec::new();
    for c in &model.reaction_clips {
        if let Some(d) = c.duration {
            durations.push((c.id, d));
        }
    }
    for p in &model.presets {
        if let (Some(id), Some(d)) = (p.clip, p.duration)
            && !durations.iter().any(|(x, _)| *x == id)
        {
            durations.push((id, d));
        }
    }
    s += "fn clip_duration(id: Id) -> Option<u32> {\n    match id {\n";
    for (id, d) in &durations {
        s += &format!("        Id::{} => Some({d}),\n", id.name());
    }
    s += "        _ => None,\n    }\n}\n";
    s += "fn emotion_duration(e: Emotion) -> Option<u32> {\n    match e.0 {\n";
    for (i, e) in model.emotions.iter().enumerate() {
        if let Some(d) = e.duration {
            s += &format!("        {i} => Some({d}),\n");
        }
    }
    s += "        _ => None,\n    }\n}\n";
    s += "fn action_duration(a: Action) -> Option<u32> {\n    match a.0 {\n";
    for (i, a) in model.actions.iter().enumerate() {
        if let Some(d) = a.duration {
            s += &format!("        {i} => Some({d}),\n");
        }
    }
    s += "        _ => None,\n    }\n}\n";
    let d = model.default_look;
    s += &format!("fn default_hat() -> Hat {{ {} }}\n", hat_code(d.hat));
    s += &format!(
        "fn default_glasses() -> Glasses {{ {} }}\n",
        glasses_code(d.glasses)
    );
    s += &format!("fn default_item() -> Item {{ {} }}\n", item_code(d.item));
    s += &format!("fn default_fur() -> Fur {{ {} }}\n", fur_code(d.fur));
    s += &format!(
        "fn default_build() -> Build {{ {} }}\n",
        build_code(d.build)
    );
    s += &format!(
        "fn default_tail() -> TailStyle {{ {} }}\n",
        tail_code(d.tail)
    );
    s += "pub const LOOK_PRESETS: &[(Id, CatLook)] = &[\n";
    for p in &model.presets {
        if let Some(id) = p.clip {
            let l = p.look;
            s += &format!(
                "    (Id::{}, CatLook {{ hat: {}, glasses: {}, item: {}, fur: {}, build: {}, tail: {}, ..CatLook::DEFAULT }}),\n",
                id.name(),
                hat_code(l.hat),
                glasses_code(l.glasses),
                item_code(l.item),
                fur_code(l.fur),
                build_code(l.build),
                tail_code(l.tail),
            );
        }
    }
    s += "];\n";
    s += "pub const EXPRESSIONS: &[(&str, Expression)] = &[\n";
    for (name, e) in &model.expressions {
        s += &format!(
            "    ({:?}, Expression {{ eyes: {}, mouth: {}, arms: {}, ears: {}, head: {}, outline: {} }}),\n",
            name,
            eyes_code(e.eyes),
            mouth_code(e.mouth),
            arms_code(e.arms),
            ears_code(e.ears),
            head_code(e.head),
            outline_code(e.outline),
        );
    }
    s += "];\n";
    std::fs::write(dir.join("reaction_tables.rs"), s).unwrap();
}

pub fn validate_render(model: &Model) {
    let mut checked = 0usize;
    for &hat in HAT_TOKENS {
        for &glasses in GLASSES_TOKENS {
            for &item in ITEM_TOKENS {
                for &fur in FUR_TOKENS {
                    for &build in BUILD_TOKENS {
                        for &tail in TAIL_TOKENS {
                            let look = CatLook {
                                hat: Hat::parse(hat).unwrap(),
                                glasses: Glasses::parse(glasses).unwrap(),
                                item: Item::parse(item).unwrap(),
                                fur: Fur::parse(fur).unwrap(),
                                build: Build::parse(build).unwrap(),
                                tail: TailStyle::parse(tail).unwrap(),
                                ..CatLook::DEFAULT
                            };
                            let pose = pet::art::Pose {
                                look,
                                ..pet::art::bob(0)
                            };
                            crate::tabby::cat(pose, 0, 0xffffff, false);
                            crate::tabby::cat(pose, 0, 0x111111, true);
                            checked += 1;
                        }
                    }
                }
            }
        }
    }
    for (name, e) in &model.expressions {
        for &ears in EARS_TOKENS {
            for &head in HEAD_TOKENS {
                for &mouth in MOUTH_TOKENS {
                    for &arms in ARMS_TOKENS {
                        for &outline in OUTLINE_TOKENS {
                            let look = CatLook {
                                ears: Ears::parse(ears).unwrap(),
                                head: HeadShape::parse(head).unwrap(),
                                mouth: Mouth::parse(mouth).unwrap(),
                                arms: Arms::parse(arms).unwrap(),
                                outline: Outline::parse(outline).unwrap(),
                                ..CatLook::DEFAULT
                            };
                            let pose = pet::art::Pose {
                                eyes: e.eyes,
                                look,
                                ..pet::art::bob(1)
                            };
                            crate::tabby::cat(pose, 1, 0xffffff, false);
                            checked += 1;
                        }
                    }
                }
            }
        }
        let _ = name;
    }
    for c in &model.reaction_clips {
        for f in 0..4 {
            let pose = bake_pose(model, c.id, f).unwrap();
            crate::tabby::cat(pose, f, 0xffffff, false);
            crate::tabby::cat(pose, f, 0x111111, true);
            checked += 1;
        }
    }
    let _ = checked;
}
