use crate::{
    app::{Import, Popup, Studio},
    demo, export,
    project::*,
    render,
};
use eframe::egui::{self, pos2, vec2, ColorImage, Context, Event, ImageData, Rect, TextureId};
use std::collections::HashMap;
use std::fs;

#[test]
fn roundtrip_and_outputs() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("Projekt ół.kadr");
    let mut project = demo::sample();
    project.style.app = "Próba / *? <>".into();
    project.style.banner_index = 2;
    project.swap(0, 2);
    assert_eq!(project.style.banner_index, 0);
    project.watch_shots.push(project.icon.clone().unwrap());
    project.style.targets.watch = true;
    project.save(&file).unwrap();
    project.save(&file).unwrap();
    let p = Project::open(&file).unwrap();
    assert!(p.style == project.style);
    assert!(p.shots[0].text == project.shots[0].text);
    assert_eq!(p.shots[0].src.raw, project.shots[0].src.raw);
    assert_eq!(p.watch_shots.len(), 1);
    assert_eq!(
        p.icon.as_ref().unwrap().raw,
        project.icon.as_ref().unwrap().raw
    );
    let items = export::items(&p);
    // 1 ikona + 1 baner + 3*3 (telefon/tablet/laptop) + 1 wear = 12 plików
    assert_eq!(items.len(), 12);
    let path = export::export(&p, &items, dir.path()).unwrap();
    let path2 = export::export(&p, &items[..1], dir.path()).unwrap();
    assert_ne!(path, path2);
    for item in &items {
        let b = fs::read(path.join(item.rel_path(&p))).unwrap();
        let img = image::load_from_memory(&b).unwrap();
        let (w, h, mode) = match item.view {
            View::Icon => {
                assert!(b.len() <= 1024 * 1024);
                (512, 512, 6)
            }
            View::Shot => {
                let (w, h) = item.target.unwrap().size(&p.style);
                (w, h, 2)
            }
            View::Banner => (1024, 500, 2),
        };
        assert_eq!((img.width(), img.height()), (w, h));
        assert_eq!(&b[24..26], &[8, mode]);
    }
    let data = fs::read(&file).unwrap();
    fs::write(&file, &data[..data.len() / 2]).unwrap();
    assert!(Project::open(&file).is_err());
}

#[test]
fn formats() {
    let mut p = demo::sample();
    p.style.targets.watch = true;
    p.watch_shots.push(p.shots[0].src.clone());
    assert!(export::validate(&p, &export::items(&p)).is_err());
    p.watch_shots[0] = p.icon.clone().unwrap();
    export::validate(&p, &export::items(&p)).unwrap();
    let out = render::render(&p, View::Shot, Target::Watch, 0, 1., true).unwrap();
    assert_eq!(out.data(), p.watch_shots[0].img.data());

    p.shots[0].text.title =
        "Zażółć gęślą jaźń. Błyskawiczny dostęp do dokumentów i raportów".into();
    p.shots[0].text.sub = "Ł".repeat(140);
    for t in [Target::Phone, Target::Tablet, Target::Laptop] {
        for i in 0..render::NAMES.len() {
            p.style.template = i;
            p.style.font = i % crate::draw::FONT_COUNT;
            p.style.below = i % 2 == 1;
            let pm = render::render(&p, View::Shot, t, 0, 1., true).unwrap();
            assert_eq!((pm.width(), pm.height()), t.size(&p.style));
            assert!(pm.pixels().iter().all(|px| px.alpha() == 255));
        }
    }
    let pl = "ąćęłńóśźżĄĆĘŁŃÓŚŹŻ";
    for f in 0..crate::draw::FONT_COUNT * 2 {
        let miss = crate::draw::missing_chars(f, pl);
        assert!(
            miss.is_empty(),
            "Font idx {f} ({}) missing Polish chars: {miss:?}",
            crate::draw::FONT_NAMES[f % crate::draw::FONT_COUNT]
        );
    }
    // Weryfikacja zapisu i odczytu najnowszych styli/czcionek.
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("nowy-styl.kadr");
    p.style.template = render::NAMES.len() - 1;
    p.style.font = crate::draw::FONT_COUNT - 1;
    p.save(&file).unwrap();
    let opened = Project::open(&file).unwrap();
    assert_eq!(opened.style.template, render::NAMES.len() - 1);
    assert_eq!(opened.style.font, crate::draw::FONT_COUNT - 1);
}

#[test]
fn import_user_files() {
    let ctx = Context::default();
    let mut app = Studio::new(&ctx);
    let dir = tempfile::tempdir().unwrap();
    let shot = dir.path().join("żółty.png");
    let ic = dir.path().join("ic.png");
    fs::write(&shot, &*app.doc.shots[0].src.raw).unwrap();
    fs::write(&ic, &*app.doc.icon.as_ref().unwrap().raw).unwrap();
    app.import(vec![shot.clone(), ic], Import::Auto);
    assert!(!app.doc.style.demo);
    assert_eq!(app.doc.shots.len(), 1);
    assert!(app.doc.style.app.is_empty());
    assert!(app.doc.icon.is_some());
    app.doc.shots[0].text.title = "Napis".into();
    app.import(vec![shot.clone()], Import::Replace);
    assert_eq!(app.doc.shots[0].text.title, "Napis");
    app.import(vec![shot; 8], Import::Shots);
    assert_eq!(app.doc.shots.len(), 8);
    assert!(matches!(app.popup, Some(Popup::Error(_))));
}

fn frame(ctx: &Context, app: &mut Studio, w: f32, h: f32, events: Vec<Event>) -> egui::FullOutput {
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(pos2(0., 0.), vec2(w, h))),
        events,
        ..Default::default()
    };
    ctx.run(input, |ctx| app.frame(ctx))
}

#[test]
fn edit_ui() {
    let ctx = Context::default();
    let mut app = Studio::new(&ctx);
    let run = |app: &mut Studio, events| {
        let _ = frame(&ctx, app, 1390., 900., events);
    };
    run(&mut app, vec![]);
    run(&mut app, vec![]);
    let click = |app: &mut Studio, x, y| {
        let pos = pos2(x, y);
        for pressed in [true, false] {
            run(
                app,
                vec![
                    Event::PointerMoved(pos),
                    Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: Default::default(),
                    },
                ],
            )
        }
        run(app, vec![])
    };
    click(&mut app, 150., 460.);
    assert_eq!(app.idx, 1);
    click(&mut app, 1206., 586.);
    assert_eq!(app.doc.style.template, 1);
    click(&mut app, 1206., 369.);
    run(&mut app, vec![Event::Text("Łódź".into())]);
    assert!(app.doc.shots[1].text.title.contains("Łódź"));
    click(&mut app, 624., 176.);
    assert_eq!(app.target, Target::Tablet);
    click(&mut app, 675., 127.);
    assert_eq!(app.view, View::Banner);
    click(&mut app, 790., 127.);
    assert_eq!(app.view, View::Icon);
    click(&mut app, 1293., 66.);
    assert!(matches!(app.popup, Some(Popup::Export(_))));
}
// Rasteryzacja trójkątów egui umożliwia kontrolę widoku bez serwera okien.
fn sample(img: &ColorImage, uv: egui::Pos2) -> [f32; 4] {
    let [w, h] = img.size;
    let x = (uv.x * w as f32 - 0.5).clamp(0., w as f32 - 1.);
    let y = (uv.y * h as f32 - 0.5).clamp(0., h as f32 - 1.);
    let (ix, iy) = (x as usize, y as usize);
    let (dx, dy) = (x.fract(), y.fract());
    let mut ret = [0.; 4];
    for (i, j, k) in [
        (ix, iy, (1. - dx) * (1. - dy)),
        (ix + 1, iy, dx * (1. - dy)),
        (ix, iy + 1, (1. - dx) * dy),
        (ix + 1, iy + 1, dx * dy),
    ] {
        let p = img.pixels[j.min(h - 1) * w + i.min(w - 1)].to_array();
        for n in 0..4 {
            ret[n] += p[n] as f32 * k;
        }
    }
    ret
}
fn snapshot(w: usize, h: usize, which: &str) {
    let ctx = Context::default();
    let mut app = Studio::new(&ctx);
    if which == "batch" {
        app.captions()
    }
    if which == "export8" {
        let shot = app.doc.shots[0].clone();
        app.doc.shots.resize(8, shot);
        app.popup = Some(Popup::Export(false))
    }
    if which == "export" {
        app.popup = Some(Popup::Export(false))
    }
    if which == "banner" {
        app.view = View::Banner
    }
    if which == "icon" {
        app.view = View::Icon;
        app.doc.style.icon_bg = Some([0x14, 0x20, 0x10]);
    }
    if which == "empty" {
        app.doc = Default::default()
    }
    let mut images = HashMap::<TextureId, ColorImage>::new();
    let mut list = vec![];
    for step in 0..5 {
        let mut ev = vec![];
        if which == "picker" && step == 1 {
            ev.push(Event::PointerMoved(pos2(w as f32 - 140., h as f32 * 0.65)));
            ev.push(Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: vec2(0., -680.),
                modifiers: Default::default(),
            });
        }
        let out = frame(&ctx, &mut app, w as f32, h as f32, ev);
        list = ctx.tessellate(out.shapes, out.pixels_per_point);
        for (id, d) in out.textures_delta.set {
            let patch = match d.image {
                ImageData::Color(c) => (*c).clone(),
                ImageData::Font(f) => ColorImage {
                    size: f.size,
                    pixels: f.srgba_pixels(None).collect(),
                },
            };
            if let Some([x, y]) = d.pos {
                let dst = images.get_mut(&id).unwrap();
                for j in 0..patch.size[1] {
                    for i in 0..patch.size[0] {
                        dst[(x + i, y + j)] = patch[(i, j)]
                    }
                }
            } else {
                images.insert(id, patch);
            }
        }
    }
    let mut buf = vec![0u8; w * h * 3];
    for primitive in list {
        let clip = primitive.clip_rect;
        let egui::epaint::Primitive::Mesh(mesh) = primitive.primitive else {
            continue;
        };
        let tex = &images[&mesh.texture_id];
        for tri in mesh.indices.chunks_exact(3) {
            let a = mesh.vertices[tri[0] as usize];
            let b = mesh.vertices[tri[1] as usize];
            let c = mesh.vertices[tri[2] as usize];
            let bounds = Rect::from_two_pos(a.pos, b.pos)
                .union(Rect::from_two_pos(a.pos, c.pos))
                .intersect(clip);
            let v = b.pos - a.pos;
            let u = c.pos - a.pos;
            let cross = |v: egui::Vec2, u: egui::Vec2| v.x * u.y - v.y * u.x;
            let area = cross(v, u);
            if area.abs() < 0.0001 {
                continue;
            }
            for y in bounds.top() as usize..(bounds.bottom().ceil() as usize).min(h) {
                for x in bounds.left() as usize..(bounds.right().ceil() as usize).min(w) {
                    let z = pos2(x as f32 + 0.50011, y as f32 + 0.50037) - a.pos;
                    let j = cross(z, u) / area;
                    let k = cross(v, z) / area;
                    let i = 1. - j - k;
                    if i.min(j).min(k) < 0. {
                        continue;
                    }
                    let uv = a.uv + (b.uv - a.uv) * j + (c.uv - a.uv) * k;
                    let mut color = sample(tex, uv);
                    for n in 0..4 {
                        color[n] *=
                            (i * a.color[n] as f32 + j * b.color[n] as f32 + k * c.color[n] as f32)
                                / 255.;
                    }
                    for n in 0..3 {
                        let o = (y * w + x) * 3 + n;
                        buf[o] = (color[n] + buf[o] as f32 * (1. - color[3] / 255.)).round() as u8
                    }
                }
            }
        }
    }
    fs::create_dir_all("target/proof").unwrap();
    image::save_buffer(
        format!("target/proof/{which}.png"),
        &buf,
        w as u32,
        h as u32,
        image::ColorType::Rgb8,
    )
    .unwrap()
}
#[test]
#[ignore]
fn preview() {
    for (w, h, name) in [
        (960, 568, "export8"),
        (1280, 800, "batch"),
        (1390, 900, "kadr"),
        (1390, 900, "picker"),
        (1000, 650, "small"),
        (1200, 768, "export"),
        (1280, 800, "banner"),
        (1200, 800, "icon"),
        (1100, 700, "empty"),
    ] {
        snapshot(w, h, name)
    }
}
#[test]
fn captions_and_icon_color() {
    let ctx = Context::default();
    let mut app = Studio::new(&ctx);
    app.captions();
    let events = vec![Event::Paste(
        "Płatności | Sprawdź saldo\r\nKonta\tWybierz rachunek\nRaporty".into(),
    )];
    let _ = frame(&ctx, &mut app, 1280., 800., events);
    let Some(Popup::Captions(lines)) = &app.popup else {
        panic!()
    };
    assert_eq!(lines[0].title, "Płatności");
    assert_eq!(lines[0].sub, "Sprawdź saldo");
    assert_eq!(lines[1].title, "Konta");
    assert_eq!(lines[1].sub, "Wybierz rachunek");
    assert_eq!(lines[2].title, "Raporty");
    assert!(lines[2].sub.is_empty());
    let ac = render::accent(&app.doc.icon.as_ref().unwrap().img);
    assert!(ac[0] > ac[1]);
}

#[test]
fn keyboard_history_and_reordering() {
    let ctx = Context::default();
    let mut app = Studio::new(&ctx);
    app.doc.style.banner_index = 0;
    let first = app.doc.shots[0].src.id;
    let mut press = |key, modifiers| {
        for pressed in [true, false] {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(pos2(0., 0.), vec2(1390., 900.))),
                modifiers,
                events: vec![Event::Key {
                    key,
                    physical_key: None,
                    pressed,
                    repeat: false,
                    modifiers,
                }],
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| app.frame(ctx));
        }
        (
            app.idx,
            app.doc.style.banner_index,
            app.doc.shots[app.idx].src.id,
            app.dirty,
        )
    };
    use egui::{Key, Modifiers};
    assert_eq!(press(Key::ArrowRight, Modifiers::ALT), (1, 1, first, true));
    assert_eq!(press(Key::Z, Modifiers::COMMAND), (0, 0, first, false));
    assert_eq!(press(Key::Y, Modifiers::COMMAND), (1, 1, first, true));
    assert_eq!(press(Key::Z, Modifiers::COMMAND), (0, 0, first, false));
    assert_eq!(press(Key::ArrowLeft, Modifiers::ALT), (0, 0, first, false));
    assert_eq!(press(Key::ArrowRight, Modifiers::ALT), (1, 1, first, true));
    assert_eq!(press(Key::Y, Modifiers::COMMAND), (1, 1, first, true));
}

#[test]
fn clone_reorder_and_translations() {
    let ctx = Context::default();
    let mut app = Studio::new(&ctx);
    let n = app.doc.shots.len();
    app.doc.style.banner_index = 1;
    app.duplicate().unwrap();
    assert_eq!(app.doc.shots.len(), n + 1);
    assert_ne!(app.doc.shots[0].src.id, app.doc.shots[1].src.id);
    assert_eq!(app.doc.style.banner_index, 2);
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("text.json");
    crate::i18n::template(&app.doc, &path).unwrap();
    let original = app.doc.style.app.clone();
    app.doc.style.app.clear();
    crate::i18n::import(&mut app.doc, &path, "pl-PL").unwrap();
    assert_eq!(app.doc.style.app, original);
    let s = fs::read_to_string(&path)
        .unwrap()
        .replace("pl-PL", "../invalid");
    fs::write(&path, s).unwrap();
    assert!(crate::i18n::import(&mut app.doc, &path, "../invalid").is_err());
}
