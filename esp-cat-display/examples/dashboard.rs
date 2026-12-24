use esp_cat::pet::{Feelings, Id};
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

fn main() -> io::Result<()> {
    let ids = [
        Id::Work,
        Id::Meeting,
        Id::Guard,
        Id::Morning,
        Id::Lunch,
        Id::Sleep,
        Id::Coffee,
        Id::Cold,
        Id::Door,
        Id::Visitor,
        Id::Rain,
        Id::Snow,
        Id::Sun,
        Id::ReactDance,
        Id::Petting,
        Id::Hearts,
        Id::Disconnected,
    ];
    let mut pixels = Vec::new();
    let mut metadata = String::from("const clips = {\n");
    for id in ids {
        let spec = id.spec();
        let offset = pixels.len() / (48 * 40 * 4);
        for f in 0..usize::from(spec.frames) {
            for color in tabby::small(id.pose(f), f, tabby::TRANSPARENT).p {
                let [_, r, g, b] = color.to_be_bytes();
                pixels.extend_from_slice(&[
                    r,
                    g,
                    b,
                    if color == tabby::TRANSPARENT { 0 } else { 255 },
                ]);
            }
        }
        let mut steps = Vec::new();
        for random in 0..100 {
            let play = (spec.play)(random, Feelings::default());
            if !play.is_empty() && !steps.contains(&play) {
                steps.push(play);
            }
        }
        let tracks = format!("{steps:?}").replace('(', "[").replace(')', "]");
        metadata.push_str(&format!(
            "  {}: [{offset}, {}, {tracks}],\n",
            id.name(),
            spec.pause
        ));
    }
    metadata.push_str("};\n");
    std::fs::write(std::env::args().nth(1).unwrap(), metadata)?;
    io::stdout().write_all(&pixels)
}
