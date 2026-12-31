use crate::{demo, draw};
use eframe::egui::*;

// Schemat TurboTorrent (czarne tło i czarna ramka okna) z bazowym kolorem Kadr (#BFFA67).
pub const BG: Color32 = col(0x000000);
pub const PANEL: Color32 = col(0x0E160B);
pub const TILE: Color32 = col(0x142010);
pub const HOVER: Color32 = col(0x1A2B14);
pub const INPUT: Color32 = col(0x000000);
pub const LINE: Color32 = col(0x2C4620);
pub const BUBBLE: Color32 = col(0x1E3514);
pub const CURTAIN: Color32 = col(0x27451A);
pub const FG: Color32 = col(0xFFFFFF);
pub const TEXT: Color32 = col(0xD8E3CF);
pub const MUTE: Color32 = col(0x94A886);
pub const ACC: Color32 = col(0xBFFA67);
pub const ACC_GLOW: Color32 = col(0xD0FF8D);
pub const BLACK: Color32 = col(0x0E1409);
pub const ACTIVE: Color32 = col(0x203517);
pub const CLOSE_RED: Color32 = col(0xD93848);

pub const WIN_BAR_H: f32 = 46.0;
pub const STATUS_H: f32 = 36.0;

pub const fn col(n: u32) -> Color32 {
    Color32::from_rgb((n >> 16) as u8, (n >> 8) as u8, n as u8)
}
pub fn rc(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w, h))
}
pub fn font(n: f32, bold: bool) -> FontId {
    if bold {
        FontId::new(n, FontFamily::Name("Bold".into()))
    } else {
        FontId::proportional(n)
    }
}
pub fn setup(ctx: &Context) {
    let mut f = FontDefinitions::default();
    for (name, data) in [("inter", draw::REG), ("bold", draw::BOLD)] {
        f.font_data
            .insert(name.into(), FontData::from_static(data).into());
    }
    f.families
        .get_mut(&FontFamily::Proportional)
        .unwrap()
        .insert(0, "inter".into());
    let mut bold = f.families[&FontFamily::Proportional].clone();
    bold.insert(0, "bold".into());
    f.families.insert(FontFamily::Name("Bold".into()), bold);
    for (i, bytes) in draw::FONT_BOLD_BYTES.iter().enumerate() {
        let key = format!("preview-f-{i}");
        f.font_data
            .insert(key.clone(), FontData::from_static(bytes).into());
        let mut fam = vec![key, "inter".into()];
        if let Some(rest) = f.families.get(&FontFamily::Proportional) {
            for r in rest {
                if r != "inter" {
                    fam.push(r.clone());
                }
            }
        }
        f.families
            .insert(FontFamily::Name(format!("f-{i}").into()), fam);
    }
    ctx.set_fonts(f);
    let mut s = Style::default();
    s.visuals = Visuals::dark();
    s.visuals.panel_fill = BG;
    s.visuals.window_fill = PANEL;
    s.visuals.window_stroke = Stroke::new(1.0_f32, LINE);
    s.visuals.extreme_bg_color = INPUT;
    s.visuals.selection.bg_fill = col(0x3B5E27);
    s.visuals.selection.stroke = Stroke::new(1.0_f32, ACC);
    s.visuals.widgets.noninteractive.bg_fill = PANEL;
    s.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, LINE);
    s.visuals.widgets.inactive.bg_fill = TILE;
    s.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, LINE);
    s.visuals.widgets.active.bg_fill = col(0x365921);
    s.visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, ACC);
    s.visuals.widgets.hovered.bg_fill = HOVER;
    s.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, ACC);
    s.visuals.override_text_color = Some(TEXT);
    s.spacing.item_spacing = vec2(8.0, 8.0);
    s.spacing.scroll = style::ScrollStyle::thin();
    s.text_styles.insert(TextStyle::Body, font(14.0, false));
    s.text_styles.insert(TextStyle::Button, font(14.0, true));
    ctx.set_style(s);
}
pub fn tx(p: &Painter, x: f32, y: f32, t: &str, n: f32, b: bool, c: Color32) {
    p.text(pos2(x, y), Align2::LEFT_CENTER, t, font(n, b), c);
}
pub fn center(p: &Painter, pt: Pos2, t: &str, n: f32, b: bool, c: Color32) {
    p.text(pt, Align2::CENTER_CENTER, t, font(n, b), c);
}
pub fn end(p: &Painter, x: f32, y: f32, t: &str, n: f32, b: bool, c: Color32) {
    p.text(pos2(x, y), Align2::RIGHT_CENTER, t, font(n, b), c);
}
pub fn cut(p: &Painter, s: &str, w: f32, sz: f32, b: bool) -> String {
    let mut s = s.chars().take(74).collect::<String>();
    let fid = font(sz, b);
    if p.layout_no_wrap(s.clone(), fid.clone(), TEXT).size().x > w {
        while !s.is_empty()
            && p.layout_no_wrap(format!("{s}…"), fid.clone(), TEXT)
                .size()
                .x
                > w
        {
            s.pop();
        }
        s.push('…')
    }
    s
}
pub fn card(p: &Painter, r: Rect, rad: u8, bg: Color32, border: Color32) {
    p.rect(r, rad, bg, Stroke::new(1.0_f32, border), StrokeKind::Inside);
}
pub fn hr(p: &Painter, x: f32, y: f32, w: f32) {
    p.line_segment([pos2(x, y), pos2(x + w, y)], Stroke::new(1.0_f32, LINE));
}
/// Dekoracyjne bąbelki przy dolnej krawędzi tła (w stylu `BackgroundBubbles` z TurboTorrenta).
pub fn draw_bubbles(p: &Painter, full: Rect) {
    let cw = full.width();
    let size = (cw * 0.30).clamp(260.0, 460.0);
    let r = size * 0.5;
    let clip = rc(full.left(), full.bottom() - size * 0.35, cw, size * 0.35);
    let cp = p.with_clip_rect(clip);
    let row1_y = full.bottom() + size * 0.77 - r;
    let row2_y = full.bottom() + size * 0.83 - r;
    for cx in [
        full.left() + cw * 0.02 + size * 0.15,
        full.left() + cw * 0.24,
        full.left() + cw * 0.50,
        full.left() + cw * 0.76,
        full.left() + cw * 0.98 - size * 0.15,
    ] {
        cp.circle_filled(pos2(cx, row1_y), r, BUBBLE);
    }
    for cx in [
        full.left() + cw * 0.14,
        full.left() + cw * 0.37,
        full.left() + cw * 0.63,
        full.left() + cw * 0.86,
    ] {
        cp.circle_filled(pos2(cx, row2_y), r, BUBBLE);
    }
}
/// Ujednolicony pasek okna w stylu TurboTorrent: ikona + Kadr | nazwa + v1.0.0 (+ opcjonalnie Przykład) oraz przyciski okna.
pub fn window_bar(
    ui: &mut Ui,
    r: Rect,
    logo: &TextureHandle,
    project_name: &str,
    demo: bool,
    dirty: bool,
    update_ver: Option<&str>,
) -> bool {
    let p = ui.painter().clone();
    p.rect_filled(r, 0, BG);

    let maximized = ui.ctx().input(|i| i.viewport().maximized.unwrap_or(false));
    let btn_w = 34.0;
    let btn_h = 28.0;
    let gap = 6.0;
    let controls_w = btn_w * 3.0 + gap * 2.0 + 18.0;
    let drag_rect = rc(
        r.left(),
        r.top(),
        (r.width() - controls_w).max(0.0),
        r.height(),
    );
    let drag = ui.interact(drag_rect, Id::new("win-drag"), Sense::click_and_drag());
    if drag.drag_started_by(PointerButton::Primary) {
        ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
    }
    if drag.double_clicked() {
        ui.ctx()
            .send_viewport_cmd(ViewportCommand::Maximized(!maximized));
    }

    // Lewa strona: identyczne proporcje jak w TurboTorrent (ikona 28x28 + nazwa + separator + projekt + v1.0.0).
    let cy = r.center().y;
    let icon_r = rc(r.left() + 18.0, cy - 14.0, 28.0, 28.0);
    Image::new((logo.id(), icon_r.size()))
        .corner_radius(8)
        .paint_at(ui, icon_r);
    let brand_x = icon_r.right() + 9.0;
    tx(&p, brand_x, cy, "Kadr", 17.5, true, FG);
    let brand_w = p
        .layout_no_wrap("Kadr".into(), font(17.5, true), FG)
        .size()
        .x;
    let div_x = brand_x + brand_w + 12.0;
    p.line_segment(
        [pos2(div_x, cy - 10.0), pos2(div_x, cy + 10.0)],
        Stroke::new(1.0_f32, LINE),
    );
    let name_x = div_x + 12.0;
    let shown = cut(
        &p,
        project_name,
        (r.width() - 560.0).clamp(80.0, 240.0),
        13.0,
        true,
    );
    tx(&p, name_x, cy, &shown, 13.0, true, FG);
    let mut cur_x = name_x + p.layout_no_wrap(shown, font(13.0, true), FG).size().x + 10.0;

    let mut badge_clicked = false;
    let ver_txt = format!("v{}", crate::updater::APP_VERSION);
    let ver_w = p
        .layout_no_wrap(ver_txt.clone(), font(11.5, true), MUTE)
        .size()
        .x
        + 18.0;
    let ver_r = rc(cur_x, cy - 11.0, ver_w, 22.0);
    let ver_resp = hit(ui, ver_r, "win-ver-badge").on_hover_text("Sprawdź aktualizacje na GitHub");
    card(
        &p,
        ver_r,
        9,
        if ver_resp.hovered() { HOVER } else { ACTIVE },
        if update_ver.is_some() || ver_resp.hovered() {
            ACC
        } else {
            LINE
        },
    );
    center(
        &p,
        ver_r.center(),
        &ver_txt,
        11.5,
        true,
        if update_ver.is_some() { ACC } else { MUTE },
    );
    if ver_resp.clicked() {
        badge_clicked = true;
    }
    cur_x = ver_r.right() + 8.0;

    if demo {
        let dr = rc(cur_x, cy - 11.0, 68.0, 22.0);
        card(&p, dr, 9, ACTIVE, LINE);
        center(&p, dr.center(), "Przykład", 11.0, true, TEXT);
        cur_x = dr.right() + 8.0;
    }
    if dirty {
        p.circle_filled(pos2(cur_x + 2.0, cy), 3.5, ACC);
        cur_x += 12.0;
    }
    if let Some(new_v) = update_ver {
        let up_txt = format!("Nowa wersja {new_v}");
        let up_w = p
            .layout_no_wrap(up_txt.clone(), font(11.0, true), BLACK)
            .size()
            .x
            + 18.0;
        let ur = rc(cur_x, cy - 11.0, up_w, 22.0);
        let uresp = hit(ui, ur, "win-upd-badge");
        card(&p, ur, 9, if uresp.hovered() { ACC_GLOW } else { ACC }, ACC);
        center(&p, ur.center(), &up_txt, 11.0, true, BLACK);
        if uresp.clicked() {
            badge_clicked = true;
        }
    }

    let y = cy - btn_h * 0.5;
    let bx = r.right() - 16.0 - (btn_w * 3.0 + gap * 2.0);
    let specs = [
        ("win-min", bx, "min", "Minimalizuj"),
        (
            "win-max",
            bx + btn_w + gap,
            if maximized { "restore" } else { "max" },
            if maximized {
                "Przywróć w dół"
            } else {
                "Maksymalizuj"
            },
        ),
        ("win-close", bx + (btn_w + gap) * 2.0, "close", "Zamknij"),
    ];
    for (id, x, kind, tip) in specs {
        let br = rc(x, y, btn_w, btn_h);
        let resp = hit(ui, br, id).on_hover_text(tip);
        let is_close = kind == "close";
        let hovered = resp.hovered();
        let bg = if hovered {
            if is_close {
                CLOSE_RED
            } else {
                ACTIVE
            }
        } else {
            PANEL
        };
        let border = if hovered {
            if is_close {
                col(0xFF5A6E)
            } else {
                ACC
            }
        } else {
            LINE
        };
        let fg = if hovered { FG } else { MUTE };
        let stroke_w = if hovered { 1.2_f32 } else { 1.0_f32 };
        p.rect(br, 9, bg, Stroke::new(stroke_w, border), StrokeKind::Inside);

        let c = br.center();
        let st = Stroke::new(1.55_f32, fg);
        match kind {
            "min" => {
                p.line_segment([c + vec2(-5.0, 0.0), c + vec2(5.0, 0.0)], st);
            }
            "max" => {
                p.rect_stroke(
                    Rect::from_center_size(c, vec2(9.5, 9.5)),
                    2,
                    st,
                    StrokeKind::Middle,
                );
            }
            "restore" => {
                let back = Rect::from_center_size(c + vec2(1.4, -1.4), vec2(7.5, 7.5));
                let front = Rect::from_center_size(c + vec2(-1.2, 1.2), vec2(7.5, 7.5));
                p.rect_stroke(back, 2, st, StrokeKind::Middle);
                p.rect(front, 2, bg, st, StrokeKind::Middle);
            }
            "close" => {
                p.line_segment([c + vec2(-4.5, -4.5), c + vec2(4.5, 4.5)], st);
                p.line_segment([c + vec2(4.5, -4.5), c + vec2(-4.5, 4.5)], st);
            }
            _ => {}
        }

        if resp.clicked() {
            match kind {
                "min" => ui.ctx().send_viewport_cmd(ViewportCommand::Minimized(true)),
                "max" | "restore" => ui
                    .ctx()
                    .send_viewport_cmd(ViewportCommand::Maximized(!maximized)),
                "close" => ui.ctx().send_viewport_cmd(ViewportCommand::Close),
                _ => {}
            }
        }
    }
    badge_clicked
}
pub fn texture(ctx: &Context, name: &str, img: &tiny_skia::Pixmap) -> TextureHandle {
    let buf = ColorImage::from_rgba_premultiplied(
        [img.width() as usize, img.height() as usize],
        img.data(),
    );
    ctx.load_texture(name, buf, TextureOptions::LINEAR)
}
pub fn logo(ctx: &Context) -> TextureHandle {
    texture(ctx, "logo", &demo::logo(112))
}
pub fn show_image(ui: &mut Ui, tex: &TextureHandle, r: Rect, rad: u8) {
    Image::new((tex.id(), r.size()))
        .corner_radius(rad)
        .paint_at(ui, r);
}
pub fn glyph(p: &Painter, at: Pos2, name: &str, c: Color32) {
    let point = |x: f32, y: f32| at + vec2(x, y);
    let path = |a: &[(f32, f32)]| {
        p.add(Shape::line(
            a.iter().map(|&(x, y)| point(x, y)).collect(),
            Stroke::new(1.6_f32, c),
        ));
    };
    let boxx = |x: f32, y: f32, w: f32, h: f32, r: u8| {
        p.rect_stroke(
            rc(at.x + x, at.y + y, w, h),
            r,
            Stroke::new(1.55_f32, c),
            StrokeKind::Middle,
        );
    };
    match name {
        "add" => {
            path(&[(-6., 0.), (6., 0.)]);
            path(&[(0., -6.), (0., 6.)]);
        }
        "file" => {
            boxx(-6., -8., 12., 16., 2);
            path(&[(-3., 0.), (3., 0.)]);
            path(&[(0., -3.), (0., 3.)]);
        }
        "folder" => {
            path(&[
                (-8., 6.),
                (-8., -6.),
                (-2., -6.),
                (0., -4.),
                (7., -4.),
                (7., -1.),
            ]);
            path(&[(-8., 6.), (-5., -1.), (9., -1.), (6., 6.), (-8., 6.)]);
        }
        "save" => {
            path(&[
                (-7., -7.),
                (4., -7.),
                (7., -4.),
                (7., 7.),
                (-7., 7.),
                (-7., -7.),
            ]);
            boxx(-3.5, 0., 7., 7., 1);
            path(&[(-3., -7.), (-3., -3.), (2., -3.), (2., -7.)]);
        }
        "out" => {
            path(&[(0., -8.), (0., 3.)]);
            path(&[(-4., -1.), (0., 3.), (4., -1.)]);
            path(&[(-7., 2.), (-7., 7.), (7., 7.), (7., 2.)]);
        }
        "screen" => {
            boxx(-5., -8., 10., 16., 2);
            path(&[(-2., 5.), (2., 5.)]);
        }
        "image" => {
            boxx(-8., -6., 16., 12., 2);
            p.circle_filled(point(-3., -2.), 1.4, c);
            path(&[(-6., 5.), (0., 0.), (5., 5.)]);
        }
        "icon" => {
            for i in [-6.5, 1.5] {
                for j in [-6.5, 1.5] {
                    boxx(i, j, 5., 5., 1)
                }
            }
        }
        "left" => path(&[(2., -5.), (-3., 0.), (2., 5.)]),
        "right" => path(&[(-2., -5.), (3., 0.), (-2., 5.)]),
        "up" => path(&[(-4., 2.), (0., -2.), (4., 2.)]),
        "down" => path(&[(-4., -2.), (0., 2.), (4., -2.)]),
        "close" => {
            path(&[(-4., -4.), (4., 4.)]);
            path(&[(4., -4.), (-4., 4.)]);
        }
        "check" => path(&[(-5., 0.), (-1., 4.), (5., -4.)]),
        "replace" => {
            path(&[(-7., -3.), (7., -3.), (3., -7.)]);
            path(&[(7., 3.), (-7., 3.), (-3., 7.)]);
        }
        "expand" => {
            for a in [-1., 1.] {
                for b in [-1., 1.] {
                    path(&[(2. * a, 7. * b), (7. * a, 7. * b), (7. * a, 2. * b)])
                }
            }
        }
        "trash" => {
            boxx(-5., -4., 10., 11., 2);
            path(&[(-8., -4.), (8., -4.)]);
            path(&[(-3., -7.), (3., -7.)]);
        }
        "pipette" => {
            path(&[
                (-6., 6.),
                (-4.5, 2.5),
                (1.5, -3.5),
                (4., -1.),
                (-2., 5.),
                (-6., 6.),
            ]);
            path(&[(0.5, -5.), (5.5, 0.)]);
            path(&[(2.5, -4.5), (5., -7.), (7., -5.), (4.5, -2.5)]);
        }
        _ => {}
    }
}
pub fn hit(ui: &mut Ui, r: Rect, id: impl std::hash::Hash) -> Response {
    ui.interact(r, ui.make_persistent_id(id), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand)
}
pub fn button(ui: &mut Ui, r: Rect, id: &str, label: &str, ico: &str, primary: bool) -> Response {
    let resp = hit(ui, r, id);
    let hover = resp.hovered() || resp.has_focus();
    let bg = match (primary, hover) {
        (true, false) => ACC,
        (true, true) => ACC_GLOW,
        (false, true) => ACTIVE,
        _ => PANEL,
    };
    let border = match (primary, hover) {
        (true, _) => bg,
        (false, true) => ACC,
        (false, false) => LINE,
    };
    let ink = if primary { BLACK } else { FG };
    let p = ui.painter();
    card(p, r, 12, bg, border);
    let w = p
        .layout_no_wrap(label.to_string(), font(13., true), ink)
        .size()
        .x;
    let pos = r.center();
    let off = if ico.is_empty() || label.is_empty() {
        0.
    } else {
        12.
    };
    if !ico.is_empty() {
        glyph(
            p,
            pos - vec2(if label.is_empty() { 0. } else { w / 2. + 4. }, 0.),
            ico,
            ink,
        )
    }
    center(p, pos + vec2(off, 0.), label, 13., true, ink);
    resp
}
pub fn small(ui: &mut Ui, r: Rect, id: impl std::hash::Hash, ico: &str, hint: &str) -> bool {
    let a = hit(ui, r, id).on_hover_text(hint);
    if a.hovered() {
        card(ui.painter(), r, 9, ACTIVE, ACC);
    }
    glyph(
        ui.painter(),
        r.center(),
        ico,
        if a.hovered() { FG } else { MUTE },
    );
    a.clicked()
}
pub fn edit(
    ui: &mut Ui,
    r: Rect,
    id: impl std::hash::Hash,
    text: &mut String,
    hint: &str,
    n: usize,
) -> bool {
    let id = ui.make_persistent_id(id);
    let active = ui.memory(|m| m.has_focus(id));
    card(ui.painter(), r, 12, INPUT, if active { ACC } else { LINE });
    let t = TextEdit::singleline(text)
        .id(id)
        .frame(false)
        .vertical_align(Align::Center)
        .margin(0.)
        .desired_width(r.width() - 24.)
        .char_limit(n)
        .text_color(FG)
        .hint_text(RichText::new(hint).color(MUTE).size(13.))
        .font(font(14., false));
    ui.put(r.shrink2(vec2(12., 1.)), t).changed()
}
pub fn segments(ui: &mut Ui, r: Rect, id: &str, labels: &[&str], selected: usize) -> usize {
    card(ui.painter(), r, 12, INPUT, LINE);
    let mut result = selected;
    let w = (r.width() - 8.) / labels.len() as f32;
    for (i, label) in labels.iter().enumerate() {
        let b = rc(
            r.left() + 4. + i as f32 * w,
            r.top() + 4.,
            w,
            r.height() - 8.,
        );
        let a = hit(ui, b, (id, i));
        if a.clicked() {
            result = i
        }
        if i == selected {
            card(ui.painter(), b, 9, ACTIVE, ACC);
        } else if a.hovered() {
            ui.painter().rect_filled(b, 9, HOVER);
        }
        center(
            ui.painter(),
            b.center(),
            label,
            12.5,
            i == selected,
            if selected == i { FG } else { MUTE },
        );
    }
    result
}
pub fn toggle(ui: &mut Ui, r: Rect, id: &str, name: &str, b: &mut bool) {
    if hit(ui, r, id).clicked() {
        *b = !*b
    }
    tx(ui.painter(), r.left(), r.center().y, name, 13., false, TEXT);
    let center = pos2(r.right() - 18., r.center().y);
    let track = Rect::from_center_size(center, vec2(36., 20.));
    card(
        ui.painter(),
        track,
        12,
        if *b { ACC } else { INPUT },
        if *b { ACC } else { LINE },
    );
    ui.painter().circle_filled(
        center + vec2(if *b { 8. } else { -8. }, 0.),
        7.,
        if *b { BLACK } else { MUTE },
    );
}
