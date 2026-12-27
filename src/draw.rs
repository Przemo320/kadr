// Jednostki układu są niezależne od rozdzielczości podglądu.
use ab_glyph::{point, Font, FontRef, PxScale, ScaleFont};
use std::sync::LazyLock;
use tiny_skia::*;
pub const REG: &[u8] = include_bytes!("../fonts/inter/Inter_400Regular.ttf");
pub const BOLD: &[u8] = include_bytes!("../fonts/inter/Inter_700Bold.ttf");

pub const FONT_NAMES: [&str; 18] = [
    "DM Sans",
    "Manrope",
    "Inter",
    "Poppins",
    "Montserrat",
    "Plus Jakarta",
    "Outfit",
    "Rubik",
    "Space Grotesk",
    "Sora",
    "Nunito",
    "Raleway",
    "Oswald",
    "Playfair",
    "JetBrains Mono",
    "Work Sans",
    "Fira Sans",
    "Lora",
];
pub const FONT_COUNT: usize = FONT_NAMES.len();

pub const FONT_BOLD_BYTES: [&[u8]; FONT_COUNT] = [
    include_bytes!("../fonts/dm-sans/DMSans_700Bold.ttf"),
    include_bytes!("../fonts/manrope/Manrope_700Bold.ttf"),
    BOLD,
    include_bytes!("../fonts/poppins/Poppins-Bold.ttf"),
    include_bytes!("../fonts/montserrat/Montserrat-Bold.ttf"),
    include_bytes!("../fonts/plus-jakarta-sans/PlusJakartaSans-Bold.ttf"),
    include_bytes!("../fonts/outfit/Outfit-Bold.ttf"),
    include_bytes!("../fonts/rubik/Rubik-Bold.ttf"),
    include_bytes!("../fonts/space-grotesk/SpaceGrotesk-Bold.ttf"),
    include_bytes!("../fonts/sora/Sora-Bold.ttf"),
    include_bytes!("../fonts/nunito/Nunito-Bold.ttf"),
    include_bytes!("../fonts/raleway/Raleway-Bold.ttf"),
    include_bytes!("../fonts/oswald/Oswald-Bold.ttf"),
    include_bytes!("../fonts/playfair-display/PlayfairDisplay-Bold.ttf"),
    include_bytes!("../fonts/jetbrains-mono/JetBrainsMono-Bold.ttf"),
    include_bytes!("../fonts/work-sans/WorkSans-Bold.ttf"),
    include_bytes!("../fonts/fira-sans/FiraSans-Bold.ttf"),
    include_bytes!("../fonts/lora/Lora-Bold.ttf"),
];

const FONT_REG_BYTES: [&[u8]; FONT_COUNT] = [
    include_bytes!("../fonts/dm-sans/DMSans_400Regular.ttf"),
    include_bytes!("../fonts/manrope/Manrope_400Regular.ttf"),
    REG,
    include_bytes!("../fonts/poppins/Poppins-Regular.ttf"),
    include_bytes!("../fonts/montserrat/Montserrat-Regular.ttf"),
    include_bytes!("../fonts/plus-jakarta-sans/PlusJakartaSans-Regular.ttf"),
    include_bytes!("../fonts/outfit/Outfit-Regular.ttf"),
    include_bytes!("../fonts/rubik/Rubik-Regular.ttf"),
    include_bytes!("../fonts/space-grotesk/SpaceGrotesk-Regular.ttf"),
    include_bytes!("../fonts/sora/Sora-Regular.ttf"),
    include_bytes!("../fonts/nunito/Nunito-Regular.ttf"),
    include_bytes!("../fonts/raleway/Raleway-Regular.ttf"),
    include_bytes!("../fonts/oswald/Oswald-Regular.ttf"),
    include_bytes!("../fonts/playfair-display/PlayfairDisplay-Regular.ttf"),
    include_bytes!("../fonts/jetbrains-mono/JetBrainsMono-Regular.ttf"),
    include_bytes!("../fonts/work-sans/WorkSans-Regular.ttf"),
    include_bytes!("../fonts/fira-sans/FiraSans-Regular.ttf"),
    include_bytes!("../fonts/lora/Lora-Regular.ttf"),
];

static FONTS: LazyLock<Vec<FontRef<'static>>> = LazyLock::new(|| {
    FONT_BOLD_BYTES
        .iter()
        .chain(FONT_REG_BYTES.iter())
        .map(|bytes| FontRef::try_from_slice(bytes).unwrap())
        .collect()
});

#[cfg(test)]
pub fn missing_chars(face: usize, sample: &str) -> Vec<char> {
    let font = &FONTS[face];
    sample
        .chars()
        .filter(|&c| font.glyph_id(c).0 == 0)
        .collect()
}
pub const WHITE: u32 = 0xffffff;
pub fn rgb(c: u32) -> [u8; 3] {
    [(c >> 16) as u8, (c >> 8) as u8, c as u8]
}
pub fn pack(c: [u8; 3]) -> u32 {
    u32::from_be_bytes([0, c[0], c[1], c[2]])
}
pub fn mix(a: u32, b: u32, t: f32) -> u32 {
    let x = rgb(a);
    let y = rgb(b);
    pack(std::array::from_fn(|i| {
        (x[i] as f32 * (1. - t) + y[i] as f32 * t).round() as u8
    }))
}
fn color(c: u32, a: u8) -> Color {
    let [r, g, b] = rgb(c);
    Color::from_rgba8(r, g, b, a)
}
pub fn round(x: f32, y: f32, w: f32, h: f32, r: f32) -> Path {
    let r = r.min(w * 0.5).min(h * 0.5);
    if r <= 0. {
        return PathBuilder::from_rect(Rect::from_xywh(x, y, w, h).unwrap());
    }
    let k = r * 0.5522848;
    let (l, t, u, b) = (x + r, y + r, x + w, y + h);
    let mut p = PathBuilder::new();
    p.move_to(l, y);
    p.line_to(u - r, y);
    p.cubic_to(u - r + k, y, u, t - k, u, t);
    p.line_to(u, b - r);
    p.cubic_to(u, b - r + k, u - r + k, b, u - r, b);
    p.line_to(l, b);
    p.cubic_to(l - k, b, x, b - r + k, x, b - r);
    p.line_to(x, t);
    p.cubic_to(x, t - k, l - k, y, l, y);
    p.close();
    p.finish().unwrap()
}
fn scale(f: &FontRef<'_>, sz: f32) -> PxScale {
    PxScale::from(sz * f.height_unscaled() / f.units_per_em().unwrap())
}
pub fn width(s: &str, sz: f32, face: usize) -> f32 {
    let font = &FONTS[face];
    let f = font.as_scaled(scale(font, sz));
    let mut prev = None;
    s.chars()
        .map(|c| {
            let id = f.glyph_id(c);
            let d = prev.map_or(0., |p| f.kern(p, id));
            prev = Some(id);
            f.h_advance(id) + d
        })
        .sum()
}
// Zmniejsz krój dopiero po próbie podziału w naturalnym miejscu.
pub fn fit(s: &str, max_w: f32, sz: f32, face: usize, two: bool) -> (Vec<String>, f32) {
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if s.is_empty() {
        return (vec![], 0.);
    }
    let w = width(&s, sz, face);
    if w <= max_w {
        return (vec![s], sz);
    }
    if two {
        let mut best = None;
        let mut best_width = w;
        for (i, _) in s.match_indices(' ') {
            let a = &s[..i];
            let b = &s[i + 1..];
            let mw = width(a, sz, face).max(width(b, sz, face));
            if mw < best_width {
                best_width = mw;
                best = Some(vec![a.to_string(), b.to_string()])
            }
        }
        if let Some(lines) = best {
            return (lines, sz * (max_w / best_width).min(1.));
        }
    }
    (vec![s], sz * max_w / w)
}
pub struct Canvas {
    pub p: Pixmap,
    pub s: f32,
    pub w: f32,
    pub h: f32,
    pub tx: Transform,
}
impl Canvas {
    pub fn new(w: u32, h: u32, scale: f32) -> Self {
        Self {
            p: Pixmap::new(
                (w as f32 * scale).round().max(1.) as u32,
                (h as f32 * scale).round().max(1.) as u32,
            )
            .unwrap(),
            s: scale,
            w: w as f32,
            h: h as f32,
            tx: Transform::from_scale(scale, scale),
        }
    }
    pub fn paint(&mut self, path: &Path, c: u32, a: u8) {
        let mut paint = Paint::default();
        paint.set_color(color(c, a));
        self.p
            .fill_path(path, &paint, FillRule::Winding, self.tx, None);
    }
    pub fn gradient(&mut self, path: &Path, pos: [f32; 4], cols: &[(f32, u32, u8)], radial: bool) {
        let [x, y, a, b] = pos;
        let start = Point::from_xy(x, y);
        let stops = cols
            .iter()
            .map(|&(n, c, alpha)| GradientStop::new(n, color(c, alpha)))
            .collect();
        let shader = if radial {
            RadialGradient::new(
                start,
                start,
                a,
                stops,
                SpreadMode::Pad,
                Transform::identity(),
            )
        } else {
            LinearGradient::new(
                start,
                Point::from_xy(a, b),
                stops,
                SpreadMode::Pad,
                Transform::identity(),
            )
        };
        if let Some(shader) = shader {
            let paint = Paint {
                shader,
                ..Default::default()
            };
            self.p
                .fill_path(path, &paint, FillRule::Winding, self.tx, None)
        }
    }
    pub fn boxx(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, c: u32, a: u8) {
        self.paint(&round(x, y, w, h, r), c, a)
    }
    pub fn circle(&mut self, x: f32, y: f32, r: f32, c: u32, a: u8) {
        self.paint(&PathBuilder::from_circle(x, y, r).unwrap(), c, a)
    }
    pub fn stroke(&mut self, path: &Path, w: f32, c: u32, a: u8) {
        let mut p = Paint::default();
        p.set_color(color(c, a));
        let stroke = Stroke {
            width: w,
            line_cap: LineCap::Round,
            line_join: LineJoin::Round,
            ..Default::default()
        };
        self.p.stroke_path(path, &p, &stroke, self.tx, None)
    }
    pub fn line(&mut self, pts: &[(f32, f32)], w: f32, c: u32, a: u8) {
        let mut p = PathBuilder::new();
        p.move_to(pts[0].0, pts[0].1);
        for &(x, y) in &pts[1..] {
            p.line_to(x, y)
        }
        self.stroke(&p.finish().unwrap(), w, c, a)
    }
    // x = lewa krawędź lub środek, y = środek optyczny wiersza.
    pub fn text(&mut self, s: &str, x: f32, y: f32, sz: f32, face: usize, c: u32, center: bool) {
        let font = &FONTS[face];
        let f = font.as_scaled(scale(font, sz * self.s));
        let mut x = (if center {
            x - width(s, sz, face) * 0.5
        } else {
            x
        }) * self.s;
        let base = (y * self.s + f.ascent() * 0.5 + f.descent() * 0.5).round();
        let (w, h) = (self.p.width() as i32, self.p.height() as i32);
        let data = self.p.data_mut();
        let ink = rgb(c);
        let mut prev = None;
        for ch in s.chars() {
            let id = f.glyph_id(ch);
            if let Some(pr) = prev {
                x += f.kern(pr, id)
            }
            prev = Some(id);
            let g = id.with_scale_and_position(f.scale, point(x, base));
            x += f.h_advance(id);
            if let Some(g) = font.outline_glyph(g) {
                let origin = g.px_bounds().min;
                g.draw(|i, j, v| {
                    let (a, b) = (origin.x as i32 + i as i32, origin.y as i32 + j as i32);
                    if a < 0 || b < 0 || a >= w || b >= h {
                        return;
                    }
                    let off = (b * w + a) as usize * 4;
                    let v = (v * 255.).round().clamp(0., 255.) as u32;
                    for (i, t) in ink.iter().enumerate() {
                        data[off + i] =
                            ((data[off + i] as u32 * (255 - v) + *t as u32 * v + 127) / 255) as u8
                    }
                    data[off + 3] = (v + (data[off + 3] as u32 * (255 - v) + 127) / 255) as u8;
                });
            }
        }
    }
    pub fn picture(&mut self, img: &Pixmap, x: f32, y: f32, w: f32, h: f32, r: f32, hires: bool) {
        let mut mask = None;
        if r > 0. {
            let mut m = Mask::new(self.p.width(), self.p.height()).unwrap();
            m.fill_path(&round(x, y, w, h, r), FillRule::Winding, true, self.tx);
            mask = Some(m)
        }
        let (tw, th) = (
            (w * self.s).round().max(1.) as u32,
            (h * self.s).round().max(1.) as u32,
        );
        let scaled;
        let src = if hires && (tw < img.width() || th < img.height()) {
            // Skalowanie kanałów z premultiplikowaną alfą zapobiega obwódkom.
            let buf = image::ImageBuffer::<image::Rgba<u8>, _>::from_raw(
                img.width(),
                img.height(),
                img.data(),
            )
            .unwrap();
            let data = image::imageops::resize(&buf, tw, th, image::imageops::FilterType::Lanczos3)
                .into_raw();
            scaled = Pixmap::from_vec(data, IntSize::from_wh(tw, th).unwrap()).unwrap();
            &scaled
        } else {
            img
        };
        let tr = self
            .tx
            .pre_translate(x, y)
            .pre_scale(w / src.width() as f32, h / src.height() as f32);
        let paint = PixmapPaint {
            quality: FilterQuality::Bicubic,
            ..Default::default()
        };
        self.p
            .draw_pixmap(0, 0, src.as_ref(), &paint, tr, mask.as_ref());
    }
}
