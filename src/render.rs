use crate::{draw::*, project::*};
use tiny_skia::{PathBuilder, Pixmap};

pub const NAMES: [&str; 18] = [
    "Zorza",
    "Sorbet",
    "Orbita",
    "Fala",
    "Papier",
    "Studio",
    "Neon",
    "Szkło",
    "Zachód",
    "Pryzmat",
    "Minimal",
    "Koral",
    "Noc",
    "Plan",
    "Miedź",
    "Świt",
    "Szmaragd",
    "Monochrom",
];
pub const BASE: [u32; 18] = [
    0x5941ed, 0xff925c, 0x85ecbb, 0x006f83, 0x678cf5, 0x242739, 0x18e09b, 0x4e7bff, 0xff5e62,
    0x8b5cf6, 0x6366f1, 0xff5b79, 0x38bdf8, 0x2563eb, 0xd97742, 0xffc371, 0x10b981, 0xbffa67,
];
pub const COLORS: [u32; 16] = [
    0x684dff, 0x287eff, 0x00b4d8, 0x09ad99, 0x10b981, 0xbffa67, 0xfacc15, 0xff973d, 0xff5e62,
    0xf5508f, 0xa855f7, 0x6366f1, 0x334155, 0x242738, 0x142010, 0xf1f5f9,
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Shade {
    Top,
    Bottom,
    Left,
    Right,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum FrameKind {
    None,
    Phone,
    Tablet,
    Laptop,
}

pub fn tone(s: &Style) -> u32 {
    s.color.map(pack).unwrap_or(BASE[s.template])
}

fn background(c: &mut Canvas, st: &Style) -> (u32, u32) {
    let (w, h) = (c.w, c.h);
    let d = w.max(h);
    let a = tone(st);
    let full = round(-1., -1., w + 2., h + 2., 0.);
    let mut ink = WHITE;
    let glow = |c: &mut Canvas, x: f32, y: f32, r: f32, color: u32, alpha: u8| {
        c.gradient(
            &full,
            [x * w, y * h, d * r, 0.],
            &[(0., color, alpha), (1., color, 0)],
            true,
        )
    };
    match st.template {
        0 => {
            let side = if st.color.is_none() {
                0xf076d4
            } else {
                mix(a, 0xff9a81, 0.6)
            };
            c.gradient(
                &full,
                [0., 0., w * 0.9, h],
                &[
                    (0., mix(a, 0x0b1254, 0.53), 255),
                    (0.44, mix(a, 0x30216c, 0.22), 255),
                    (1., mix(a, 0xbcdcff, 0.48), 255),
                ],
                false,
            );
            glow(c, 1., 0.07, 0.44, mix(a, 0xbb78ff, 0.3), 200);
            glow(c, 0., 0.64, 0.47, side, 215);
            glow(c, 1., 0.89, 0.5, 0x70e2ff, 179);
            for i in 0..3 {
                let y = h * (0.43 + 0.112 * i as f32);
                let mut p = PathBuilder::new();
                p.move_to(-2., y + 0.21 * h);
                p.cubic_to(
                    0.35 * w,
                    y - 0.09 * h,
                    0.76 * w,
                    y + 0.3 * h,
                    w + 2.,
                    y - 0.12 * h,
                );
                p.line_to(w + 2., h + 2.);
                p.line_to(-2., h + 2.);
                p.close();
                let p = p.finish().unwrap();
                c.gradient(
                    &p,
                    [w, y, 0., h],
                    &[(0., WHITE, 65), (0.5, WHITE, 4), (1., WHITE, 68)],
                    false,
                );
                c.stroke(&p, 1.8, WHITE, 70);
            }
        }
        1 => {
            ink = 0x291e2a;
            c.gradient(
                &full,
                [0., 0., w, h],
                &[(0., mix(a, WHITE, 0.8), 255), (1., mix(a, WHITE, 0.3), 255)],
                false,
            );
            glow(c, 0.08, 0.7, 0.55, mix(a, 0xff5353, 0.42), 206);
            glow(c, 1., 0.7, 0.5, 0xffe6a3, 240);
            for i in 0..4 {
                let r = (0.24 + 0.065 * i as f32) * d;
                c.stroke(
                    &PathBuilder::from_circle(w * 0.5, h * 0.64, r).unwrap(),
                    1.7,
                    WHITE,
                    134,
                );
            }
        }
        2 => {
            c.p.fill(tiny_skia::Color::from_rgba8(10, 14, 24, 255));
            glow(c, 0.42, 0.66, 0.5, a, 177);
            glow(c, 1., 1., 0.37, a, 80);
            let t = c.tx;
            c.tx = t.pre_rotate_at(-26., w * 0.52, h * 0.6);
            for i in 0..15 {
                let r = (0.23 + 0.018 * i as f32) * d;
                let mut p = PathBuilder::new();
                p.push_oval(
                    tiny_skia::Rect::from_xywh(w * 0.52 - r, h * 0.6 - r * 0.57, r * 2., r * 1.14)
                        .unwrap(),
                );
                c.stroke(&p.finish().unwrap(), 1.6, mix(a, WHITE, 0.3), 148 - i * 8);
            }
            c.tx = t;
        }
        3 => {
            c.gradient(
                &full,
                [0., 0., w, h],
                &[
                    (0., mix(a, 0x052a46, 0.7), 255),
                    (0.6, mix(a, 0x06404b, 0.2), 255),
                    (1., mix(a, 0x13dfb0, 0.55), 255),
                ],
                false,
            );
            for k in 0..38 {
                let t = k as f32 / 37.;
                let mut p = PathBuilder::new();
                p.move_to(-3., h * (0.38 + t * 0.35));
                p.cubic_to(
                    0.3 * w,
                    h * (0.9 + t * 0.28),
                    w * 0.72,
                    h * (0.33 + t * 0.5),
                    w + 3.,
                    h * (0.52 + t * 0.37),
                );
                c.stroke(&p.finish().unwrap(), 2., WHITE, 95 - k * 2);
            }
            glow(c, 0.08, 0.94, 0.43, a, 137);
        }
        4 => {
            ink = 0x151828;
            c.p.fill(tiny_skia::Color::WHITE);
            c.paint(&full, mix(a, WHITE, 0.90), 255);
            c.circle(w * 0.35, h * 0.83, 0.40 * d, mix(a, WHITE, 0.34), 255);
            c.circle(w * 0.9, h * 0.79, 0.26 * d, mix(a, WHITE, 0.12), 255);
            c.stroke(
                &PathBuilder::from_circle(w * 0.9, h * 0.79, 0.28 * d).unwrap(),
                2.,
                WHITE,
                215,
            );
        }
        6 => {
            // Neon: cyber czerń + świecący horyzont + siatka perspektywiczna.
            c.p.fill(tiny_skia::Color::from_rgba8(6, 9, 14, 255));
            glow(c, 0.5, 0.62, 0.56, a, 165);
            glow(c, 0.12, 0.15, 0.35, mix(a, 0x00e5ff, 0.5), 75);
            glow(c, 0.9, 0.9, 0.42, mix(a, 0xff2ec4, 0.42), 95);
            let hz = h * 0.58;
            c.line(&[(0., hz), (w, hz)], 2., mix(a, WHITE, 0.45), 140);
            for i in 1..12 {
                let t = (i as f32 / 11.).powf(1.85);
                let y = hz + (h - hz) * t;
                c.line(
                    &[(0., y), (w, y)],
                    1.4,
                    mix(a, WHITE, 0.25),
                    (30. + 65. * t) as u8,
                );
            }
            for i in -7..=7 {
                let bx = w * 0.5 + i as f32 * w * 0.17;
                let tx = w * 0.5 + i as f32 * w * 0.032;
                c.line(&[(tx, hz), (bx, h + 4.)], 1.2, mix(a, WHITE, 0.25), 55);
            }
        }
        7 => {
            // Szkło: wielobarwny gradient + półprzezroczyste tafle szkła z jasną obwódką.
            c.gradient(
                &full,
                [0., 0., w, h],
                &[
                    (0., mix(a, 0x0f172a, 0.55), 255),
                    (0.55, a, 255),
                    (1., mix(a, 0x93c5fd, 0.52), 255),
                ],
                false,
            );
            glow(c, 0.86, 0.2, 0.45, mix(a, 0xf472b6, 0.45), 145);
            glow(c, 0.15, 0.84, 0.48, mix(a, 0x22d3ee, 0.55), 140);
            let t = c.tx;
            for (cx, cy, bw, bh, rot, al) in [
                (0.24, 0.34, 0.56, 0.34, -14., 38u8),
                (0.72, 0.72, 0.64, 0.42, 11., 46u8),
                (0.52, 0.54, 0.52, 0.26, -6., 28u8),
            ] {
                c.tx = t.pre_rotate_at(rot, w * cx, h * cy);
                let card_p = round(
                    w * (cx - bw * 0.5),
                    h * (cy - bh * 0.5),
                    w * bw,
                    h * bh,
                    d * 0.035,
                );
                c.gradient(
                    &card_p,
                    [
                        w * (cx - bw * 0.5),
                        h * (cy - bh * 0.5),
                        w * (cx + bw * 0.5),
                        h * (cy + bh * 0.5),
                    ],
                    &[(0., WHITE, al + 26), (1., WHITE, al / 2)],
                    false,
                );
                c.stroke(&card_p, 1.8, WHITE, 110);
            }
            c.tx = t;
        }
        8 => {
            // Zachód: ciepły gradient horyzontu + świecące słońce + miękkie pasy chmur.
            c.gradient(
                &full,
                [0., 0., 0., h],
                &[
                    (0., mix(a, 0x1b1448, 0.74), 255),
                    (0.45, mix(a, 0x9b2c67, 0.42), 255),
                    (0.78, a, 255),
                    (1., mix(a, 0xffd166, 0.65), 255),
                ],
                false,
            );
            glow(c, 0.5, 0.68, 0.58, mix(a, 0xffd166, 0.65), 185);
            let sr = d * 0.16;
            let sun = PathBuilder::from_circle(w * 0.5, h * 0.66, sr).unwrap();
            c.gradient(
                &sun,
                [w * 0.5, h * 0.66 - sr, w * 0.5, h * 0.66 + sr],
                &[(0., 0xfff3b0, 230), (1., mix(a, 0xff6b6b, 0.4), 190)],
                false,
            );
            for (y_f, thick, al) in [(0.71, 0.028, 70u8), (0.78, 0.04, 52u8), (0.86, 0.06, 42u8)] {
                c.boxx(-4., h * y_f, w + 8., h * thick, 0., 0x1b1448, al);
            }
        }
        9 => {
            // Pryzmat: geometryczne ukośne promienie i warstwy faset.
            c.gradient(
                &full,
                [0., 0., w, h],
                &[
                    (0., mix(a, 0x0b0e26, 0.76), 255),
                    (0.55, mix(a, 0x1e1b4b, 0.48), 255),
                    (1., mix(a, 0x38bdf8, 0.35), 255),
                ],
                false,
            );
            let beams: [([(f32, f32); 3], u32, u8); 4] = [
                (
                    [(0., 0.18), (0.95, 0.62), (0., 1.05)],
                    mix(a, WHITE, 0.25),
                    52,
                ),
                (
                    [(1.02, 0.), (0.28, 0.55), (1.02, 0.96)],
                    mix(a, 0x22d3ee, 0.45),
                    62,
                ),
                (
                    [(0.12, 1.02), (0.62, 0.24), (1.02, 1.02)],
                    mix(a, 0xf472b6, 0.35),
                    42,
                ),
                ([(-0.02, 0.64), (0.58, 0.38), (0.42, 1.04)], a, 70),
            ];
            for (pts, col, al) in beams {
                let mut p = PathBuilder::new();
                p.move_to(pts[0].0 * w, pts[0].1 * h);
                p.line_to(pts[1].0 * w, pts[1].1 * h);
                p.line_to(pts[2].0 * w, pts[2].1 * h);
                p.close();
                let path = p.finish().unwrap();
                c.paint(&path, col, al);
                c.stroke(&path, 1.5, WHITE, 42);
            }
            glow(c, 0.52, 0.48, 0.42, mix(a, WHITE, 0.4), 70);
        }
        10 => {
            // Minimal: bardzo jasne czyste tło + cienkie łuki geometryczne + akcentowa kropka.
            ink = 0x141824;
            c.paint(&full, mix(a, WHITE, 0.93), 255);
            c.circle(w * 0.88, h * 0.16, d * 0.085, mix(a, WHITE, 0.42), 255);
            c.circle(w * 0.06, h * 0.92, d * 0.18, mix(a, WHITE, 0.65), 255);
            for (rx, ry, rr, al) in [(0.5, 0.72, 0.46, 110u8), (0.5, 0.72, 0.56, 65u8)] {
                c.stroke(
                    &PathBuilder::from_circle(w * rx, h * ry, d * rr).unwrap(),
                    1.6,
                    mix(a, 0x141824, 0.25),
                    al,
                );
            }
        }
        11 => {
            // Koral: odważny podział duotone + ukośny blok + subtelne kropki.
            c.gradient(
                &full,
                [0., 0., w, h],
                &[(0., mix(a, 0x1f0a1d, 0.48), 255), (1., a, 255)],
                false,
            );
            let mut split = PathBuilder::new();
            split.move_to(-2., h * 0.68);
            split.line_to(w + 2., h * 0.42);
            split.line_to(w + 2., h + 2.);
            split.line_to(-2., h + 2.);
            split.close();
            c.paint(&split.finish().unwrap(), mix(a, 0xffd166, 0.38), 118);
            glow(c, 0.85, 0.88, 0.42, 0xffdf7e, 110);
            for row in 0..5 {
                for col_i in 0..5 {
                    let dx = w * (0.06 + col_i as f32 * 0.042);
                    let dy = h * (0.76 + row as f32 * 0.036);
                    c.circle(dx, dy, d * 0.0045, WHITE, 65);
                }
            }
        }
        12 => {
            // Noc: głęboki granat + miękkie gwiezdne punkty + aureola za urządzeniem.
            c.gradient(
                &full,
                [w * 0.5, h * 0.45, d * 0.78, 0.],
                &[(0., mix(a, 0x0f1c38, 0.72), 255), (1., 0x04070e, 255)],
                true,
            );
            glow(c, 0.5, 0.56, 0.45, a, 110);
            c.stroke(
                &PathBuilder::from_circle(w * 0.5, h * 0.56, d * 0.25).unwrap(),
                2.0,
                mix(a, WHITE, 0.45),
                95,
            );
            c.stroke(
                &PathBuilder::from_circle(w * 0.5, h * 0.56, d * 0.33).unwrap(),
                1.2,
                mix(a, WHITE, 0.3),
                50,
            );
            for i in 0..42u32 {
                let fx = ((i.wrapping_mul(73856093) ^ 0x9e3779b9) % 1000) as f32 / 1000.;
                let fy = ((i.wrapping_mul(19349663) ^ 0x517cc1b7) % 1000) as f32 / 1000.;
                let rad = d * (0.0016 + (i % 3) as f32 * 0.0011);
                c.circle(fx * w, fy * h, rad, WHITE, 55 + ((i * 19) % 120) as u8);
            }
        }
        13 => {
            // Plan: estetyka blueprint / siatka techniczna z liniami pomiarowymi.
            c.gradient(
                &full,
                [0., 0., w, h],
                &[
                    (0., mix(a, 0x0b1730, 0.76), 255),
                    (1., mix(a, 0x102a5c, 0.56), 255),
                ],
                false,
            );
            let step = (d / 18.).max(24.);
            let mut gx = 0.;
            let mut idx_x = 0;
            while gx <= w {
                let al = if idx_x % 4 == 0 { 52 } else { 22 };
                c.line(&[(gx, 0.), (gx, h)], 1.0, WHITE, al);
                gx += step;
                idx_x += 1;
            }
            let mut gy = 0.;
            let mut idx_y = 0;
            while gy <= h {
                let al = if idx_y % 4 == 0 { 52 } else { 22 };
                c.line(&[(0., gy), (w, gy)], 1.0, WHITE, al);
                gy += step;
                idx_y += 1;
            }
            glow(c, 0.5, 0.6, 0.5, a, 95);
            let m = d * 0.035;
            let l = d * 0.032;
            for (cx, cy, sx, sy) in [
                (m, m, 1., 1.),
                (w - m, m, -1., 1.),
                (m, h - m, 1., -1.),
                (w - m, h - m, -1., -1.),
            ] {
                c.line(
                    &[(cx, cy + sy * l), (cx, cy), (cx + sx * l, cy)],
                    1.8,
                    WHITE,
                    115,
                );
            }
        }
        14 => {
            // Miedź: luksusowe ciemne tło espresso + metaliczne łuki + szampańska poświata.
            c.gradient(
                &full,
                [0., 0., w, h],
                &[
                    (0., 0x110c09, 255),
                    (0.55, mix(a, 0x261812, 0.72), 255),
                    (1., mix(a, 0x140d0a, 0.55), 255),
                ],
                false,
            );
            glow(c, 0.72, 0.34, 0.48, mix(a, 0xf6c186, 0.45), 145);
            glow(c, 0.14, 0.86, 0.44, a, 120);
            for i in 0..6 {
                let r = d * (0.28 + i as f32 * 0.075);
                c.stroke(
                    &PathBuilder::from_circle(w * 0.86, h * 0.86, r).unwrap(),
                    if i == 0 { 2.4 } else { 1.3 },
                    mix(a, 0xffe0b2, 0.65),
                    135 - i * 18,
                );
            }
        }
        15 => {
            // Świt: jasny pastelowy poranek (lawenda -> brzoskwinia -> złoto) + bokeh.
            ink = 0x261b2e;
            c.gradient(
                &full,
                [0., 0., w, h],
                &[
                    (0., mix(a, 0xf8ebff, 0.72), 255),
                    (0.52, mix(a, 0xffe4d6, 0.62), 255),
                    (1., mix(a, 0xffeed0, 0.38), 255),
                ],
                false,
            );
            glow(c, 0.86, 0.24, 0.45, mix(a, 0xc4b5fd, 0.5), 140);
            glow(c, 0.18, 0.78, 0.48, mix(a, 0xfda4af, 0.45), 145);
            for (bx, by, br, al) in [
                (0.18, 0.32, 0.11, 78u8),
                (0.82, 0.58, 0.16, 62u8),
                (0.62, 0.86, 0.09, 90u8),
                (0.32, 0.82, 0.06, 98u8),
            ] {
                c.circle(w * bx, h * by, d * br, WHITE, al);
            }
        }
        16 => {
            // Szmaragd: głębia zieleni/akcentu + płynne szerokie wstęgi świetlne.
            c.gradient(
                &full,
                [0., 0., w * 0.4, h],
                &[
                    (0., 0x051410, 255),
                    (0.5, mix(a, 0x062c22, 0.68), 255),
                    (1., mix(a, 0x6ee7b7, 0.35), 255),
                ],
                false,
            );
            glow(c, 0.8, 0.82, 0.52, a, 160);
            glow(c, 0.12, 0.25, 0.35, mix(a, 0x34d399, 0.4), 70);
            for i in 0..4 {
                let fy = h * (0.46 + i as f32 * 0.105);
                let mut p = PathBuilder::new();
                p.move_to(-6., fy);
                p.cubic_to(
                    w * 0.32,
                    fy - h * 0.12,
                    w * 0.68,
                    fy + h * 0.14,
                    w + 6.,
                    fy - h * 0.05,
                );
                p.line_to(w + 6., fy + h * 0.055);
                p.cubic_to(
                    w * 0.68,
                    fy + h * 0.21,
                    w * 0.32,
                    fy - h * 0.05,
                    -6.,
                    fy + h * 0.065,
                );
                p.close();
                c.paint(&p.finish().unwrap(), mix(a, WHITE, 0.42), 34 - i * 5);
            }
        }
        17 => {
            // Monochrom: elegancki grafit + subtelne ukośne paski i akcentowa linia.
            c.gradient(
                &full,
                [0., 0., w, h],
                &[(0., 0x0a0b0f, 255), (1., 0x1d2028, 255)],
                false,
            );
            let t = c.tx;
            c.tx = t.pre_rotate_at(-28., w * 0.5, h * 0.5);
            for i in -8..14 {
                c.boxx(
                    i as f32 * d * 0.08,
                    -d * 0.6,
                    d * 0.028,
                    d * 2.2,
                    0.,
                    WHITE,
                    8,
                );
            }
            c.tx = t;
            glow(c, 0.5, 0.92, 0.48, a, 105);
            c.boxx(
                w * 0.07,
                h * 0.028,
                w * 0.16,
                (d * 0.005).max(3.),
                d * 0.003,
                a,
                220,
            );
        }
        _ => {
            c.paint(&full, a, 255);
            let [r, g, b] = rgb(a);
            if 299 * r as u32 + 587 * g as u32 + 114 * b as u32 > 151000 {
                ink = 0x10111a
            }
        }
    }
    (
        ink,
        if ink == WHITE {
            mix(WHITE, a, 0.16)
        } else {
            mix(ink, WHITE, 0.18)
        },
    )
}

fn contrast(c: &mut Canvas, st: &Style, ink: u32, shade: Shade) {
    if ink != WHITE || st.template == 5 {
        return;
    }
    let (w, h) = (c.w, c.h);
    let [r, g, b] = rgb(tone(st));
    let luma = 0.299 * r as f32 + 0.587 * g as f32 + 0.114 * b as f32;
    let bright = ((luma - 120.) * 0.9).clamp(0., 115.) as u8;
    let full = round(-1., -1., w + 2., h + 2., 0.);
    let stops = |opacity: u8| {
        [
            (0., 0x0e0a28, opacity),
            (0.54, 0x0e0a28, (opacity as u16 * 3 / 4) as u8),
            (1., 0x0e0a28, 0),
        ]
    };
    match shade {
        Shade::Left => {
            let alpha = match st.template {
                0 | 8 | 11 => bright.max(86),
                3 | 7 | 9 => bright.max(64),
                _ => bright,
            };
            if alpha > 0 {
                c.gradient(&full, [0., 0., w * 0.78, 0.], &stops(alpha), false);
            }
        }
        Shade::Right => {
            let alpha = match st.template {
                0 | 8 | 11 => bright.max(86),
                3 | 7 | 9 => bright.max(64),
                _ => bright,
            };
            if alpha > 0 {
                c.gradient(&full, [w, 0., w * 0.22, 0.], &stops(alpha), false);
            }
        }
        Shade::Bottom => {
            let alpha = match st.template {
                0 | 8 => 149,
                3 | 7 | 11 => 119,
                _ => bright,
            };
            if alpha > 0 {
                c.gradient(&full, [0., h, 0., h * 0.66], &stops(alpha), false);
            }
        }
        Shade::Top => {
            if bright > 0 {
                c.gradient(&full, [0., 0., 0., h * 0.4], &stops(bright), false);
            }
        }
    }
}

fn choose_frame(enabled: bool, target: Target, dedicated: bool, iw: f32, ih: f32) -> FrameKind {
    if !enabled {
        return FrameKind::None;
    }
    let aspect = iw.max(ih) / iw.min(ih).max(1.);
    match target {
        Target::Phone => FrameKind::Phone,
        Target::Tablet => {
            if dedicated || aspect < 1.72 {
                FrameKind::Tablet
            } else {
                FrameKind::Phone
            }
        }
        Target::Laptop => {
            if iw >= ih {
                FrameKind::Laptop
            } else {
                FrameKind::Phone
            }
        }
        Target::Watch => FrameKind::None,
    }
}

fn device(c: &mut Canvas, src: &Source, area: [f32; 4], kind: FrameKind, angle: f32, hires: bool) {
    let [cx, cy, aw, ah] = area;
    let (iw, ih) = (src.img.width() as f32, src.img.height() as f32);
    let angle = if kind == FrameKind::Laptop {
        angle * 0.35
    } else {
        angle
    };
    let rad = angle.to_radians().abs();
    let (sin, cos) = rad.sin_cos();

    // Zostaw margines na bazę laptopa, żeby cały sprzęt mieścił się w obszarze.
    let (aw_eff, ah_eff) = if kind == FrameKind::Laptop {
        (aw * 0.85, ah * 0.87)
    } else {
        (aw, ah)
    };
    let scale = (aw_eff / (iw * cos + ih * sin)).min(ah_eff / (ih * cos + iw * sin));
    let (w, h) = (iw * scale, ih * scale);
    let short = w.min(h);

    let y_shift = if kind == FrameKind::Laptop {
        -short * 0.028
    } else {
        0.
    };
    let (x, y) = (cx - w / 2., cy + y_shift - h / 2.);
    let t = c.tx;
    c.tx = t.pre_rotate_at(angle, cx, cy);

    match kind {
        FrameKind::None => {
            for i in (0..15).rev() {
                let pad = i as f32 * short * 0.006;
                c.boxx(
                    x - pad,
                    y - pad + short * 0.043,
                    w + pad * 2.,
                    h + pad * 2.,
                    pad,
                    0x060622,
                    (16 - i) as u8,
                );
            }
            c.picture(&src.img, x, y, w, h, 0., hires);
        }
        FrameKind::Phone => {
            let r = short * 0.064;
            let edge = short * 0.025;
            for i in (0..15).rev() {
                let pad = i as f32 * short * 0.006 + edge;
                c.boxx(
                    x - pad,
                    y - pad + short * 0.043,
                    w + pad * 2.,
                    h + pad * 2.,
                    r + pad,
                    0x060622,
                    (16 - i) as u8,
                );
            }
            for (p, color) in [
                (1., 0x0e0e16),
                (0.91, 0xadaebb),
                (0.75, 0x393844),
                (0.62, 0x08090e),
            ] {
                let e = edge * p;
                c.boxx(x - e, y - e, w + 2. * e, h + 2. * e, r + e, color, 255)
            }
            c.picture(&src.img, x, y, w, h, r, hires);
        }
        FrameKind::Tablet => {
            let r = short * 0.026;
            let edge = short * 0.036;
            for i in (0..15).rev() {
                let pad = i as f32 * short * 0.0055 + edge;
                c.boxx(
                    x - pad,
                    y - pad + short * 0.036,
                    w + pad * 2.,
                    h + pad * 2.,
                    r + pad,
                    0x060622,
                    (16 - i) as u8,
                );
            }
            for (p, color) in [
                (1., 0x101119),
                (0.93, 0xb2b4c2),
                (0.82, 0x2c2d37),
                (0.72, 0x08090e),
            ] {
                let e = edge * p;
                c.boxx(x - e, y - e, w + 2. * e, h + 2. * e, r + e, color, 255)
            }
            c.picture(&src.img, x, y, w, h, r, hires);
            // Subtelna kamera na górnej ramce tabletu.
            c.circle(x + w * 0.5, y - edge * 0.46, edge * 0.14, 0x262938, 255);
            c.circle(x + w * 0.5, y - edge * 0.46, edge * 0.06, 0x454d6b, 255);
        }
        FrameKind::Laptop => {
            let r = short * 0.015;
            let edge = short * 0.024;
            let chin = edge * 1.45;
            let lid_w = w + 2. * edge;
            let lid_h = h + edge + chin;
            let lid_x = x - edge;
            let lid_y = y - edge;
            let base_w = lid_w * 1.15;
            let base_h = short * 0.044;
            let base_x = cx - base_w * 0.5;
            let base_y = lid_y + lid_h - short * 0.004;

            // Cień pod ekranem i bazą laptopa.
            for i in (0..14).rev() {
                let pad = i as f32 * short * 0.005;
                c.boxx(
                    lid_x - pad,
                    lid_y - pad + short * 0.032,
                    lid_w + 2. * pad,
                    lid_h + 2. * pad,
                    r + edge + pad,
                    0x060622,
                    (12 - i.min(11)) as u8,
                );
                c.boxx(
                    base_x - pad * 1.4,
                    base_y + base_h * 0.25 + pad * 0.5,
                    base_w + 2.8 * pad,
                    base_h * 0.9 + pad,
                    base_h * 0.5 + pad,
                    0x05051b,
                    (16 - i) as u8,
                );
            }

            // Pokrywa ekranu.
            c.boxx(
                lid_x - edge * 0.14,
                lid_y - edge * 0.14,
                lid_w + edge * 0.28,
                lid_h + edge * 0.14,
                r + edge,
                0xb7bac8,
                255,
            );
            c.boxx(lid_x, lid_y, lid_w, lid_h, r + edge * 0.85, 0x0b0c12, 255);
            c.picture(&src.img, x, y, w, h, r * 0.6, hires);
            c.circle(cx, y - edge * 0.5, edge * 0.16, 0x2a2d3d, 255);

            // Aluminiowa baza laptopa.
            let base_path = round(base_x, base_y, base_w, base_h, base_h * 0.42);
            c.gradient(
                &base_path,
                [base_x, base_y, base_x, base_y + base_h],
                &[
                    (0., 0xd4d7e3, 255),
                    (0.58, 0x9b9fae, 255),
                    (1., 0x565966, 255),
                ],
                false,
            );
            c.boxx(
                base_x + base_h * 0.25,
                base_y,
                base_w - base_h * 0.5,
                base_h * 0.16,
                0.,
                0xf0f2f8,
                160,
            );
            // Wcięcie do otwierania pokrywy.
            let notch_w = base_w * 0.135;
            let notch_h = base_h * 0.34;
            c.boxx(
                cx - notch_w * 0.5,
                base_y,
                notch_w,
                notch_h,
                notch_h * 0.45,
                0x646777,
                255,
            );
        }
    }
    c.tx = t;
}

fn labels(
    c: &mut Canvas,
    text: &CopyText,
    st: &Style,
    area: [f32; 4],
    sizes: (f32, f32),
    left: bool,
    colors: (u32, u32),
) {
    let [x, y, w, h] = area;
    let (title, ts) = fit(&text.title, w, sizes.0, st.font, true);
    let (sub, ss) = fit(&text.sub, w, sizes.1, st.font + FONT_COUNT, h > 255.);
    let gap = if title.is_empty() || sub.is_empty() {
        0.
    } else {
        sizes.0 * 0.22
    };
    let total = ts * 1.07 * title.len() as f32 + ss * 1.2 * sub.len() as f32 + gap;
    let factor = if total > h { h / total } else { 1. };
    let mut top = y + (h - total * factor) / 2.;
    for (lines, size, dy, font, col) in [
        (&title, ts, 1.07, st.font, colors.0),
        (&sub, ss, 1.2, st.font + FONT_COUNT, colors.1),
    ] {
        for line in lines {
            c.text(
                line,
                if left { x } else { x + w / 2. },
                top + size * dy * factor / 2.,
                size * factor,
                font,
                col,
                !left,
            );
            top += size * dy * factor
        }
        top += gap * factor;
    }
}

// Cache only the preview base. Text is painted on a copy, never into the cache.
#[derive(PartialEq)]
struct BaseKey(Style, Target, u64, bool, bool, u32);
thread_local! {static BASES:std::cell::RefCell<std::collections::VecDeque<(BaseKey,Pixmap,(u32,u32))>>=Default::default();}
fn base(
    c: &mut Canvas,
    key: BaseKey,
    hires: bool,
    paint: impl FnOnce(&mut Canvas) -> (u32, u32),
) -> (u32, u32) {
    if hires {
        return paint(c);
    }
    if let Some((image, ink)) = BASES.with(|q| {
        q.borrow()
            .iter()
            .find(|r| r.0 == key)
            .map(|r| (r.1.clone(), r.2))
    }) {
        c.p = image;
        return ink;
    }
    let ink = paint(c);
    BASES.with(|q| {
        let mut q = q.borrow_mut();
        q.push_front((key, c.p.clone(), ink));
        q.truncate(4)
    });
    ink
}
pub fn render(
    p: &Project,
    view: View,
    target: Target,
    idx: usize,
    scale: f32,
    hires: bool,
) -> Option<Pixmap> {
    let st = &p.style;
    let (w, h) = match view {
        View::Icon => (512, 512),
        View::Banner => (1024, 500),
        View::Shot => target.size(st),
    };
    let mut c = Canvas::new(w, h, scale);
    match view {
        View::Icon => {
            let src = p.icon.as_ref()?;
            if let Some(bg) = st.icon_bg {
                c.boxx(0., 0., 512., 512., 0., pack(bg), 255)
            }
            let k = 512. * (1. - 0.02 * st.icon_margin as f32)
                / src.img.width().max(src.img.height()) as f32;
            let (w, h) = (k * src.img.width() as f32, k * src.img.height() as f32);
            c.picture(&src.img, (512. - w) / 2., (512. - h) / 2., w, h, 0., hires);
        }
        View::Banner => {
            let src = p.shots.get(st.banner_index).filter(|_| st.banner_image);
            if src.is_none() && st.app.trim().is_empty() && st.slogan.trim().is_empty() {
                return None;
            }
            let colors = background(&mut c, st);
            contrast(&mut c, st, colors.0, Shade::Left);
            let area = if let Some(s) = src {
                device(
                    &mut c,
                    &s.src,
                    [755., 250., 318., 388.],
                    FrameKind::None,
                    if matches!(st.template, 5 | 10 | 17) {
                        0.
                    } else {
                        5.
                    },
                    hires,
                );
                [100., 95., 454., 310.]
            } else {
                [140., 95., 744., 310.]
            };
            labels(
                &mut c,
                &CopyText {
                    title: st.app.clone(),
                    sub: st.slogan.clone(),
                },
                st,
                area,
                (71., 27.),
                src.is_some(),
                colors,
            );
        }
        View::Shot => {
            if target == Target::Watch {
                let src = p.watch_shots.get(idx)?;
                if !src.square() {
                    return None;
                }
                c.picture(&src.img, 0., 0., 512., 512., 0., hires);
                return Some(c.p);
            }
            let s = p.shots.get(idx)?;
            let (src, dedicated) = s.for_target(target);
            let (wf, hf) = (w as f32, h as f32);
            let short = wf.min(hf);
            let portrait = hf > wf;
            let empty = s.text.title.trim().is_empty() && s.text.sub.trim().is_empty();
            let two_col = !portrait && src.img.height() > src.img.width() && !empty;

            let key = BaseKey(
                st.clone(),
                target,
                src.id,
                dedicated,
                empty,
                scale.to_bits(),
            );
            let layer = |c: &mut Canvas| {
                let colors = background(c, st);
                if !empty {
                    let shade = if two_col {
                        if st.below {
                            Shade::Right
                        } else {
                            Shade::Left
                        }
                    } else if st.below {
                        Shade::Bottom
                    } else {
                        Shade::Top
                    };
                    contrast(c, st, colors.0, shade);
                }

                colors
            };
            let tilted = match st.template {
                1 => -6.,
                3 => 5.,
                7 => -4.,
                9 => 4.,
                11 => -5.,
                15 => 5.,
                _ => 0.,
            };
            let left = matches!(st.template, 2 | 4 | 7 | 10 | 13 | 16);
            let frame_kind = choose_frame(
                st.frame,
                target,
                dedicated,
                src.img.width() as f32,
                src.img.height() as f32,
            );
            let pad = if st.frame {
                short * 0.068
            } else {
                short * 0.044
            };

            if two_col {
                let (dev_cx, text_x) = if st.below {
                    (wf * 0.29, wf * 0.53)
                } else {
                    (wf * 0.71, wf * 0.072)
                };
                let colors = base(&mut c, key, hires, |c| {
                    let colors = layer(c);
                    device(
                        c,
                        src,
                        [dev_cx, hf * 0.5, wf * 0.43, hf - 2. * pad],
                        frame_kind,
                        tilted,
                        hires,
                    );
                    colors
                });
                labels(
                    &mut c,
                    &s.text,
                    st,
                    [text_x, hf * 0.22, wf * 0.40, hf * 0.56],
                    (short * 0.102, short * 0.043),
                    true,
                    colors,
                );
            } else {
                let strip = if empty {
                    0.
                } else if portrait {
                    hf * 0.174
                } else {
                    hf * 0.188
                };
                let text_y = if st.below { hf - strip } else { 0. };
                let top = if st.below { 0. } else { strip };
                let space = if empty {
                    2. * pad
                } else if portrait {
                    pad + short * 0.039
                } else {
                    pad + short * 0.032
                };
                let area = [
                    wf * 0.5,
                    top + (hf - strip) * 0.5
                        + if empty {
                            0.
                        } else if st.below {
                            short * 0.011
                        } else {
                            -short * 0.011
                        },
                    wf - 2. * pad,
                    hf - strip - space,
                ];
                let colors = base(&mut c, key, hires, |c| {
                    let colors = layer(c);
                    device(c, src, area, frame_kind, tilted, hires);
                    colors
                });
                if !empty {
                    let margin = if portrait { wf * 0.065 } else { wf * 0.052 };
                    let sizes = if portrait {
                        (wf * 0.087, wf * 0.040)
                    } else {
                        (short * 0.067, short * 0.033)
                    };
                    let top_pad = if portrait {
                        strip * 0.105
                    } else {
                        strip * 0.08
                    };
                    let v_trim = if portrait {
                        strip * 0.168
                    } else {
                        strip * 0.15
                    };
                    labels(
                        &mut c,
                        &s.text,
                        st,
                        [margin, text_y + top_pad, wf - 2. * margin, strip - v_trim],
                        sizes,
                        left,
                        colors,
                    );
                }
            }
        }
    }
    Some(c.p)
}

#[test]
#[ignore]
fn proofs() {
    let mut p = crate::demo::sample();
    std::fs::create_dir_all("target/proof").unwrap();
    let cols = 6u32;
    let rows = (NAMES.len() as u32).div_ceil(cols);
    let tw = 216u32;
    let th = 384u32;
    let pad = 12u32;
    let mut grid = Canvas::new(
        cols * tw + (cols + 1) * pad,
        rows * th + (rows + 1) * pad,
        1.,
    );
    grid.p.fill(tiny_skia::Color::from_rgba8(0, 0, 0, 255));
    for i in 0..NAMES.len() {
        p.style.template = i;
        let pm = render(&p, View::Shot, Target::Phone, i % 3, 0.20, false).unwrap();
        let gx = (i as u32 % cols) * (tw + pad) + pad;
        let gy = (i as u32 / cols) * (th + pad) + pad;
        grid.picture(&pm, gx as f32, gy as f32, tw as f32, th as f32, 10., false);
        grid.boxx(
            gx as f32 + 6.,
            (gy + th - 30) as f32,
            160.,
            24.,
            6.,
            0x0E160B,
            225,
        );
        grid.text(
            &format!("{i}: {}", NAMES[i]),
            gx as f32 + 14.,
            (gy + th - 18) as f32,
            14.,
            2,
            0xBFFA67,
            false,
        );
    }
    grid.p.save_png("target/proof/templates_grid.png").unwrap();

    let fw = 860u32;
    let row_h = 42u32;
    let mut fg = Canvas::new(fw, FONT_COUNT as u32 * row_h + 24, 1.);
    fg.p.fill(tiny_skia::Color::from_rgba8(14, 22, 11, 255));
    for i in 0..FONT_COUNT {
        let y = 12. + i as f32 * row_h as f32 + row_h as f32 * 0.5;
        fg.text(
            &format!("{:02}  {}:", i, FONT_NAMES[i]),
            20.,
            y,
            16.,
            2,
            0x94A886,
            false,
        );
        fg.text(
            "Zażółć gęślą jaźń — Sonora 2026!",
            220.,
            y,
            23.,
            i,
            0xFFFFFF,
            false,
        );
    }
    fg.p.save_png("target/proof/fonts_grid.png").unwrap();

    p.style.template = 0;
    for t in [Target::Tablet, Target::Laptop] {
        render(&p, View::Shot, t, 0, 0.5, true)
            .unwrap()
            .save_png(format!("target/proof/{}.png", t.prefix()))
            .unwrap();
    }
    render(&p, View::Banner, Target::Phone, 0, 1., true)
        .unwrap()
        .save_png("target/proof/output-banner.png")
        .unwrap();
}

// Dominująca barwa spośród nasyconych, nieprzezroczystych próbek ikony.
pub fn accent(pix: &Pixmap) -> [u8; 3] {
    let mut bins = vec![(0u64, [0u64; 3]); 4096];
    for px in pix
        .pixels()
        .iter()
        .step_by((pix.pixels().len() / 60000).max(1))
    {
        if px.alpha() < 128 {
            continue;
        }
        let col = px.demultiply();
        let a = [col.red(), col.green(), col.blue()];
        let k = (a[0] as usize / 16) * 256 + (a[1] as usize / 16) * 16 + (a[2] as usize / 16);
        let sat = (a.iter().max().unwrap() - a.iter().min().unwrap()) as u64;
        let weight = 64 + sat * sat;
        bins[k].0 += weight;
        for (j, &v) in a.iter().enumerate() {
            bins[k].1[j] += v as u64 * weight;
        }
    }
    let (w, sums) = bins.into_iter().max_by_key(|t| t.0).unwrap();
    if w == 0 {
        return rgb(BASE[0]);
    }
    sums.map(|v| (v / w) as u8)
}
