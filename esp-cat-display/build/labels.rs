use std::collections::BTreeMap;
use std::sync::OnceLock;

#[cfg(feature = "bake-labels")]
type Masks = BTreeMap<String, Vec<u8>>;
#[cfg(not(feature = "bake-labels"))]
type Masks = BTreeMap<&'static str, &'static [u8]>;

#[cfg(not(feature = "bake-labels"))]
fn masks() -> &'static Masks {
    static DATA: OnceLock<Masks> = OnceLock::new();
    DATA.get_or_init(|| {
        let mut data = include_bytes!("labels.raster").as_slice();
        let mut masks = Masks::new();
        while !data.is_empty() {
            let key_len = usize::from(data[0]);
            let len = u32::from_le_bytes(data[1..5].try_into().unwrap()) as usize;
            let key = std::str::from_utf8(&data[5..5 + key_len]).unwrap();
            let (samples, rest) = data[5 + key_len..].split_at(len);
            assert_eq!(samples.len() % 8, 0);
            assert!(masks.insert(key, samples).is_none());
            data = rest;
        }
        masks
    })
}

pub fn draw(cx: i32, cy: i32, size: f32, text: &str, mut pixel: impl FnMut(i32, i32, f32)) {
    let key = format!("{cx}/{cy}/{size}/{text}");
    #[cfg(not(feature = "bake-labels"))]
    let samples = masks()
        .get(key.as_str())
        .unwrap_or_else(|| panic!("Missing label {key}, run make labels"));
    #[cfg(feature = "bake-labels")]
    let mut masks = MASKS.lock().unwrap();
    #[cfg(feature = "bake-labels")]
    let samples = masks
        .entry(key)
        .or_insert_with(|| rasterize(cx, cy, size, text));
    for s in samples.chunks_exact(8) {
        let x = i16::from_le_bytes([s[0], s[1]]);
        let y = i16::from_le_bytes([s[2], s[3]]);
        pixel(
            cx + i32::from(x),
            cy + i32::from(y),
            f32::from_le_bytes(s[4..].try_into().unwrap()),
        );
    }
}

#[cfg(feature = "bake-labels")]
static MASKS: std::sync::Mutex<Masks> = std::sync::Mutex::new(Masks::new());

#[cfg(feature = "bake-labels")]
fn rasterize(cx: i32, cy: i32, size: f32, text: &str) -> Vec<u8> {
    use skrifa::{
        FontRef, MetadataProvider,
        instance::{LocationRef, Size},
        outline::DrawSettings,
    };
    static FONT: OnceLock<Vec<u8>> = OnceLock::new();
    let font = FONT.get_or_init(|| {
        let path = std::env::var("ESP_CAT_FONT").expect("set ESP_CAT_FONT to a bold TTF");
        println!("cargo:rerun-if-changed={path}");
        std::fs::read(path).unwrap()
    });
    let face = FontRef::new(font).unwrap();
    let location = LocationRef::default();
    let metrics = face.metrics(Size::unscaled(), location);
    let scale = size / (metrics.ascent - metrics.descent);
    let glyphs = face.glyph_metrics(Size::unscaled(), location);
    let outlines = face.outline_glyphs();
    let cmap = face.charmap();
    let ids = text
        .chars()
        .map(|c| cmap.map(c).unwrap_or_else(|| panic!("Missing glyph: {c}")));
    let advance = |id| glyphs.advance_width(id).unwrap() * scale;
    let mut x = if cx < 0 {
        -cx as f32
    } else {
        cx as f32 - ids.clone().map(advance).sum::<f32>() * 0.5
    };
    let y = cy as f32 + metrics.ascent * scale * 0.39;
    let mut samples = Vec::new();
    for id in ids {
        let bounds = glyphs.bounds(id).unwrap();
        let left = (bounds.x_min * scale + x.fract()).floor() + x.trunc();
        let top = (-bounds.y_max * scale + y.fract()).floor() + y.trunc();
        let w = (bounds.x_max * scale + x.fract()).ceil() + x.trunc() - left;
        let h = (-bounds.y_min * scale + y.fract()).ceil() + y.trunc() - top;
        let mut pen = Pen {
            raster: Rasterizer::new(w as usize, h as usize),
            offset: point(x - left, y - top),
            scale,
            origin: bounds.x_min - glyphs.left_side_bearing(id).unwrap(),
            first: point(0., 0.),
            last: point(0., 0.),
        };
        x += advance(id);
        if w == 0. || h == 0. {
            continue;
        }
        outlines
            .get(id)
            .unwrap()
            .draw(DrawSettings::unhinted(Size::unscaled(), location), &mut pen)
            .unwrap();
        pen.raster.for_each_pixel_2d(|a, b, v| {
            if v != 0. {
                samples.extend(
                    i16::try_from(a as i32 + left as i32 - cx)
                        .unwrap()
                        .to_le_bytes(),
                );
                samples.extend(
                    i16::try_from(b as i32 + top as i32 - cy)
                        .unwrap()
                        .to_le_bytes(),
                );
                samples.extend(v.to_le_bytes());
            }
        });
    }
    samples
}

#[cfg(feature = "bake-labels")]
pub fn save() {
    let mut data = Vec::new();
    for (key, samples) in MASKS.lock().unwrap().iter() {
        data.push(u8::try_from(key.len()).unwrap());
        data.extend(u32::try_from(samples.len()).unwrap().to_le_bytes());
        data.extend(key.as_bytes());
        data.extend(samples);
    }
    std::fs::write(
        std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("labels.raster"),
        data,
    )
    .unwrap();
}

#[cfg(feature = "bake-labels")]
use ab_glyph_rasterizer::{Point, Rasterizer, point};

#[cfg(feature = "bake-labels")]
struct Pen {
    raster: Rasterizer,
    scale: f32,
    origin: f32,
    offset: Point,
    first: Point,
    last: Point,
}

#[cfg(feature = "bake-labels")]
impl Pen {
    fn at(&self, x: f32, y: f32) -> Point {
        point((x + self.origin) * self.scale, -y * self.scale) + self.offset
    }
}

#[cfg(feature = "bake-labels")]
impl skrifa::outline::OutlinePen for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.first = self.at(x, y);
        self.last = self.first;
    }
    fn line_to(&mut self, x: f32, y: f32) {
        let next = self.at(x, y);
        self.raster.draw_line(self.last, next);
        self.last = next;
    }
    fn quad_to(&mut self, a: f32, b: f32, x: f32, y: f32) {
        let next = self.at(x, y);
        self.raster.draw_quad(self.last, self.at(a, b), next);
        self.last = next;
    }
    fn curve_to(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) {
        let next = self.at(x, y);
        self.raster
            .draw_cubic(self.last, self.at(a, b), self.at(c, d), next);
        self.last = next;
    }
    fn close(&mut self) {
        self.raster.draw_line(self.last, self.first);
        self.last = self.first;
    }
}
