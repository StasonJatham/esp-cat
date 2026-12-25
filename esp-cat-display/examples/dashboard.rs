use esp_cat::animation::{V2_ANIMATIONS, V2Outcome, parse_simple_react};
use esp_cat::pet::{ALL, Context, Engine, Feelings};
use std::collections::HashMap;
use std::io::{self, Write};

type Color = u32;
pub struct Canvas {
    w: usize,
    h: usize,
    p: Vec<Color>,
}
impl Canvas {
    fn new(w: usize, h: usize, bg: Color) -> Self {
        Self {
            w,
            h,
            p: vec![bg; w * h],
        }
    }
}

mod pet {
    pub use esp_cat::pet::art;
}
#[path = "../art/tabby/mod.rs"]
pub mod tabby;

fn track_js(track: &[[usize; 2]]) -> String {
    for start in 0..track.len().min(32) {
        let rest = &track[start..];
        for width in 1..=16.min(rest.len() / 4) {
            let cycle = &rest[..width];
            let count = rest
                .chunks_exact(width)
                .take_while(|part| *part == cycle)
                .count();
            if count * width >= 32 {
                let intro = &track[..start];
                let end = &rest[count * width..];
                return format!(
                    "[...{intro:?},...Array({count}).fill({cycle:?}).flat(),...{end:?}]"
                );
            }
        }
    }
    format!("{track:?}")
}

#[derive(Default)]
struct Atlas {
    ids: HashMap<Vec<Color>, usize>,
    pixels: Vec<u8>,
}

impl Atlas {
    fn insert(&mut self, frame: Canvas) -> usize {
        let index = self.ids.len();
        *self.ids.entry(frame.p).or_insert_with_key(|colors| {
            for color in colors {
                let [_, r, g, b] = color.to_be_bytes();
                self.pixels.extend_from_slice(&[
                    r,
                    g,
                    b,
                    if *color == tabby::TRANSPARENT { 0 } else { 255 },
                ]);
            }
            index
        })
    }
}

fn main() -> io::Result<()> {
    let output = std::env::args()
        .nth(1)
        .ok_or_else(|| io::Error::other("Missing metadata path"))?;
    let mut atlas = Atlas::default();
    let mut metadata = String::from("const clips = {\n");
    for &id in ALL {
        let spec = id.spec();
        let frames: Vec<_> = (0..usize::from(spec.frames))
            .map(|f| {
                atlas.insert(tabby::small_with_padding::<46>(
                    id.pose(f),
                    f,
                    tabby::TRANSPARENT,
                ))
            })
            .collect();
        let encode = |play: esp_cat::pet::Steps| {
            play.iter()
                .map(|&(i, ms)| [frames[usize::from(i)], ms as usize])
                .collect::<Vec<_>>()
        };
        let enter = encode(spec.enter);
        let mut steps = Vec::new();
        let mut weights = Vec::<u32>::new();
        for random in 0..600 {
            let track = encode((spec.play)(random, Feelings::default()));
            if let Some(i) = steps.iter().position(|t| *t == track) {
                weights[i] += 1;
            } else {
                steps.push(track);
                weights.push(1);
            }
        }
        metadata.push_str(&format!(
            "  {}: [{}, {}, {steps:?}, {enter:?}, {weights:?}],\n",
            id.name(),
            frames[0],
            spec.pause
        ));
    }
    let ctx = Context {
        online: true,
        hour: 10,
        ..Context::default()
    };
    for anim in V2_ANIMATIONS {
        let state = parse_simple_react(&[anim.name, "85", "0", "100", "-"])
            .map_err(|err| io::Error::other(format!("Invalid preset {}: {err:?}", anim.name)))?;
        let mut engine = Engine::new(ctx, 0);
        if engine.react_v2(state, 0) != V2Outcome::Accepted {
            return Err(io::Error::other(format!("Rejected preset {}", anim.name)));
        }
        let mut track: Vec<[usize; 2]> = Vec::new();
        let end = engine
            .v2_active()
            .ok_or_else(|| io::Error::other(format!("Inactive preset {}", anim.name)))?
            .until;
        let mut now = 0;
        while now < end {
            engine.advance(ctx, now, (now as u32).wrapping_add(1));
            let f = usize::from(engine.frame.index);
            let mut pose = anim.clip.pose(f);
            engine
                .v2_composition(now)
                .ok_or_else(|| {
                    io::Error::other(format!("Missing composition {} at {now}", anim.name))
                })?
                .apply_pose(&mut pose);
            let frame = atlas.insert(tabby::small_with_padding::<46>(pose, f, tabby::TRANSPARENT));
            let next = engine.due.min(now + 100).min(end);
            if next <= now {
                return Err(io::Error::other(format!("Stalled preset {}", anim.name)));
            }
            let delay = (next - now) as usize;
            if let Some(last) = track.last_mut().filter(|last| last[0] == frame) {
                last[1] += delay;
            } else {
                track.push([frame, delay]);
            }
            now = next;
        }
        let first = track
            .first()
            .ok_or_else(|| io::Error::other(format!("Empty preset {}", anim.name)))?;
        metadata.push_str(&format!(
            "  {}: [{}, 0, [{}]],\n",
            anim.name,
            first[0],
            track_js(&track)
        ));
    }
    metadata.push_str("};\n");
    if atlas
        .ids
        .keys()
        .any(|frame| frame[..48].iter().any(|&pixel| pixel != tabby::TRANSPARENT))
    {
        return Err(io::Error::other(
            "Animation reaches top edge of dashboard atlas",
        ));
    }
    std::fs::write(output, metadata)?;
    io::stdout().write_all(&atlas.pixels)
}
