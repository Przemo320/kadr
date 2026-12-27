// Własne, fikcyjne widoki aplikacji muzycznej wyłącznie do prezentacji szablonów.
use crate::{draw::*, project::*};
use tiny_skia::{PathBuilder, Pixmap};
pub fn logo(size: u32) -> Pixmap {
    const ICON_PNG: &[u8] = include_bytes!("../assets/kadr_icon.png");
    let src = image::load_from_memory(ICON_PNG)
        .expect("Nieprawidłowy plik assets/kadr_icon.png")
        .into_rgba8();
    let resized = if src.width() == size && src.height() == size {
        src
    } else {
        image::imageops::resize(&src, size, size, image::imageops::FilterType::Lanczos3)
    };
    let mut pm = Pixmap::new(size, size).unwrap();
    let out = pm.data_mut();
    for (dst, px) in out.chunks_exact_mut(4).zip(resized.pixels()) {
        let a = px[3] as u32;
        dst[0] = ((px[0] as u32 * a + 127) / 255) as u8;
        dst[1] = ((px[1] as u32 * a + 127) / 255) as u8;
        dst[2] = ((px[2] as u32 * a + 127) / 255) as u8;
        dst[3] = px[3];
    }
    let mut c = Canvas::new(size, size, 1.0);
    let rad = (size as f32 * 0.22).round();
    c.picture(&pm, 0.0, 0.0, size as f32, size as f32, rad, false);
    c.p
}
const PINK: u32 = 0xff896f;
const DIM: u32 = 0xafaac3;
const DARK: u32 = 0x14121e;
fn icon() -> Pixmap {
    let mut c = Canvas::new(512, 512, 1.);
    c.gradient(
        &round(0., 0., 512., 512., 0.),
        [40., 20., 490., 470.],
        &[
            (0., 0xffb661, 255),
            (0.5, 0xff725e, 255),
            (1., 0xb23bba, 255),
        ],
        false,
    );
    for (i, h) in [84., 165., 268., 148., 193., 93.].iter().enumerate() {
        c.boxx(
            97. + i as f32 * 56.,
            256. - h / 2.,
            36.,
            *h,
            18.,
            WHITE,
            255,
        )
    }
    c.p
}
fn album(n: usize) -> Pixmap {
    let mut c = Canvas::new(640, 640, 1.);
    let colors = [
        [0x412680, 0xf06e88, 0xffbd71, 0xffefb7, 0x211744],
        [0x132f60, 0x4288cb, 0xfaac93, 0xffedc4, 0x061d3d],
        [0x382050, 0xbb5fec, 0xf89aaf, 0xffd0b5, 0x231435],
        [0x0d474c, 0x35b9af, 0xffde99, 0xfff1cb, 0x042934],
        [0x732f63, 0xfd6961, 0xffbf6a, 0xffeeaf, 0x401539],
    ][n % 5];
    let [sky, mid, lo, sun, ink] = colors;
    let full = round(0., 0., 640., 640., 0.);
    c.gradient(
        &full,
        [150., 0., 400., 640.],
        &[
            (0., sky, 255),
            (0.33, mid, 255),
            (0.58, lo, 255),
            (1., mid, 255),
        ],
        false,
    );
    let (x, y) = (364. - (n % 3) as f32 * 80., 256. + n as f32 * 8.);
    c.gradient(
        &full,
        [x, y, 248., 0.],
        &[(0., sun, 190), (1., sun, 0)],
        true,
    );
    c.circle(x, y, 104., sun, 255);
    for i in 0..68 {
        c.circle(
            ((i * 97 + 11) % 640) as f32,
            ((i * 73 + 17) % 210) as f32,
            if i % 3 == 0 { 1.8 } else { 0.9 },
            WHITE,
            131,
        );
    }
    for k in 0..6 {
        let mut path = PathBuilder::new();
        path.move_to(-4., 650.);
        for i in -1..=321 {
            let x = i as f32 * 2.;
            let t = k as f32;
            let y = 312.
                + 44. * t
                + (x * 0.012 + 1.6 * t + n as f32).sin() * 39.
                + (x * 0.024 + 4.1 * t).cos() * 17.
                + (x * 0.11 + t).sin() * 4.
                + (x * 0.34).cos() * 2.;
            path.line_to(x, y);
        }
        path.line_to(644., 650.);
        path.close();
        let path = path.finish().unwrap();
        let col = mix(mid, ink, (k + 1) as f32 / 6.);
        c.gradient(
            &path,
            [0., 300. + k as f32 * 42., 60., 435. + k as f32 * 42.],
            &[(0., col, 255), (1., mix(col, lo, 0.38), 255)],
            false,
        );
    }
    for i in 0..3 {
        let x = 110. + i as f32 * 42.;
        let y = 175. - (i % 2) as f32 * 23. - i as f32 * 7.;
        c.line(
            &[(x, y), (x + 10., y + 5.), (x + 20., y - 2.)],
            3.,
            ink,
            230,
        )
    }
    c.p
}
fn player(c: &mut Canvas, album: &Pixmap) {
    c.text("TERAZ GRAM", 380., 106., 23., 2, WHITE, true);
    c.line(&[(65., 100.), (79., 113.), (93., 100.)], 4., WHITE, 255);
    for i in 0..3 {
        c.circle(663. + i as f32 * 12., 106., 3.2, WHITE, 255)
    }
    c.picture(album, 62., 182., 636., 636., 34., false);
    c.text("Sundown", 62., 910., 54., 0, WHITE, false);
    c.text("Luna Mare", 64., 971., 34., 3, DIM, false);
    let mut heart = PathBuilder::new();
    heart.move_to(660., 953.);
    heart.cubic_to(563., 884., 660., 876., 660., 913.);
    heart.cubic_to(664., 876., 751., 886., 660., 953.);
    heart.close();
    c.paint(&heart.finish().unwrap(), PINK, 255);
    c.boxx(64., 1057., 632., 8., 4., WHITE, 52);
    c.boxx(64., 1057., 259., 8., 4., PINK, 255);
    c.circle(323., 1061., 13., PINK, 255);
    c.text("1:32", 64., 1108., 23., 3, DIM, false);
    c.text("3:48", 646., 1108., 23., 3, DIM, false);
    c.circle(380., 1233., 76., WHITE, 255);
    c.boxx(354., 1204., 18., 58., 4., DARK, 255);
    c.boxx(388., 1204., 18., 58., 4., DARK, 255);
    for sign in [-1., 1.] {
        let x = 380. + sign * 186.;
        let mut p = PathBuilder::new();
        p.move_to(x - sign * 21., 1207.);
        p.line_to(x + sign * 16., 1233.);
        p.line_to(x - sign * 21., 1259.);
        p.close();
        c.paint(&p.finish().unwrap(), WHITE, 255);
        c.boxx(x + sign * 20. - 4., 1207., 8., 52., 3., WHITE, 255);
    }
    c.line(
        &[(65., 1216.), (73., 1216.), (96., 1251.), (107., 1251.)],
        4.,
        DIM,
        255,
    );
    c.line(
        &[(65., 1251.), (73., 1251.), (96., 1216.), (107., 1216.)],
        4.,
        DIM,
        255,
    );
    for y in [1218., 1233., 1248.] {
        c.line(&[(654., y), (690., y)], 4., DIM, 255)
    }
    c.text("Kolejka odtwarzania", 380., 1385., 26., 3, DIM, true)
}
fn library(c: &mut Canvas, albums: &[Pixmap], n: usize) {
    c.text(
        if n == 1 {
            "Twoje playlisty"
        } else {
            "Odkrywaj"
        },
        54.,
        143.,
        56.,
        0,
        WHITE,
        false,
    );
    for (i, t) in ["Wszystkie", "Albumy", "Artyści"].iter().enumerate() {
        let x = 54. + i as f32 * 213.;
        c.boxx(
            x,
            228.,
            194.,
            68.,
            34.,
            if i == 0 { PINK } else { 0x332c42 },
            255,
        );
        c.text(
            t,
            x + 97.,
            262.,
            27.,
            0,
            if i == 0 { DARK } else { WHITE },
            true,
        )
    }
    if n == 1 {
        for (i, t) in [
            "Nocne miasto",
            "Dobre tempo",
            "Koncentracja",
            "Wieczorny luz",
        ]
        .iter()
        .enumerate()
        {
            let x = 54. + (i % 2) as f32 * 340.;
            let y = 363. + (i / 2) as f32 * 441.;
            c.picture(&albums[i + 1], x, y, 309., 309., 22., false);
            c.text(t, x, y + 353., 31., 0, WHITE, false);
            c.text(
                &format!("{} utworów", 36 + i * 7),
                x,
                y + 396.,
                25.,
                3,
                DIM,
                false,
            );
        }
    } else {
        c.picture(&albums[3], 54., 354., 650., 650., 32., false);
        c.boxx(54., 850., 650., 154., 24., 0x0f1931, 130);
        c.text("Z dala od miasta", 88., 916., 43., 0, WHITE, false);
        c.text("Spokojne brzmienia", 88., 967., 27., 3, WHITE, false);
        c.text("Na dziś", 54., 1092., 39., 0, WHITE, false);
        for i in 0..3 {
            c.picture(
                &albums[i + 1],
                54. + 223. * i as f32,
                1154.,
                202.,
                202.,
                17.,
                false,
            )
        }
    }
    for (i, s) in ["Start", "Biblioteka", "Szukaj"].iter().enumerate() {
        c.text(
            s,
            153. + 226. * i as f32,
            1410.,
            27.,
            0,
            if i == n { PINK } else { DIM },
            true,
        )
    }
}
fn screen(n: usize, albums: &[Pixmap]) -> Pixmap {
    let mut c = Canvas::new(760, 1500, 1.);
    c.gradient(
        &round(0., 0., 760., 1500., 0.),
        [10., 0., 380., 1320.],
        &[
            (0., [0x4c283e, 0x252447, 0x133139][n], 255),
            (0.68, DARK, 255),
            (1., 0x101018, 255),
        ],
        false,
    );
    c.text("9:41", 60., 42., 24., 2, WHITE, false);
    for i in 0..4 {
        let h = 7. + i as f32 * 4.;
        c.boxx(606. + i as f32 * 8., 52. - h, 5., h, 2., WHITE, 255)
    }
    c.boxx(653., 33., 36., 18., 5., WHITE, 255);
    c.boxx(691., 38., 3., 8., 1., WHITE, 255);
    if n == 0 {
        player(&mut c, &albums[0])
    } else {
        library(&mut c, albums, n)
    }
    c.boxx(280., 1473., 200., 8., 4., WHITE, 235);
    c.p
}
fn source(name: &str, pm: Pixmap) -> Source {
    Source::new(format!("{name}.png"), pm.encode_png().unwrap(), BUDGET).unwrap()
}
pub fn sample() -> Project {
    let albums: Vec<_> = (0..5).map(album).collect();
    let mut p = Project {
        icon: Some(source("sonora", icon())),
        style: Style {
            demo: true,
            app: "Sonora".into(),
            slogan: "Muzyka w Twoim rytmie".into(),
            ..Default::default()
        },
        ..Default::default()
    };
    for (i, (name, title, sub)) in [
        (
            "odtwarzacz",
            "Twój rytm dnia",
            "Ulubiona muzyka zawsze pod ręką",
        ),
        (
            "biblioteka",
            "Twoje playlisty",
            "Zbierz utwory na każdą okazję",
        ),
        (
            "odkrywaj",
            "Odkrywaj muzykę",
            "Znajdź nowe brzmienia dla siebie",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        p.shots.push(Shot::new(
            source(name, screen(i, &albums)),
            CopyText {
                title: title.into(),
                sub: sub.into(),
            },
        ));
    }
    p
}
#[test]
#[ignore]
fn app_ico() {
    use image::codecs::ico::{IcoEncoder, IcoFrame};
    let frames: Vec<_> = [16, 24, 32, 48, 64, 128, 256]
        .map(|s| {
            IcoFrame::with_encoded(
                logo(s).encode_png().unwrap(),
                s,
                s,
                image::ExtendedColorType::Rgba8,
            )
            .unwrap()
        })
        .into_iter()
        .collect();
    IcoEncoder::new(std::fs::File::create("assets/kadr.ico").unwrap())
        .encode_images(&frames)
        .unwrap();
}
