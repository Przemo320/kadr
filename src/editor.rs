use crate::{
    app::{Action, Import, Key, PickTarget, Popup, Studio},
    draw::{self, Canvas, FONT_COUNT, FONT_NAMES},
    project::{CopyText, Source, Target, View},
    render::{self, COLORS, NAMES},
    widgets::*,
};
use eframe::egui::*;

fn scroll(ui: &mut Ui, r: Rect, id: &str, content: impl FnOnce(&mut Ui, f32, f32, f32) -> f32) {
    let inner = r.shrink2(vec2(1., 8.));
    let mut child = ui.new_child(
        UiBuilder::new()
            .id_salt(id)
            .max_rect(inner)
            .layout(Layout::top_down(Align::Min)),
    );
    child.set_clip_rect(inner);
    ScrollArea::vertical()
        .drag_to_scroll(false)
        .id_salt(id)
        .auto_shrink([false, false])
        .show(&mut child, |ui| {
            let o = ui.cursor().min;
            let h = content(ui, o.x + 17., o.y + 10., inner.width() - 34.);
            ui.expand_to_include_rect(Rect::from_min_size(
                o,
                vec2(inner.width(), (h + 18. - o.y).max(inner.height())),
            ))
        });
}
fn para(ui: &Ui, x: f32, y: f32, w: f32, s: &str) -> f32 {
    let p = ui.painter();
    let g = p.layout(s.to_owned(), font(12.5, false), MUTE, w);
    let h = g.size().y;
    p.galley(pos2(x, y), g, MUTE);
    y + h
}
fn heading(p: &Painter, x: f32, y: f32, t: &str) {
    tx(p, x, y, t, 16., true, FG)
}
fn label(p: &Painter, x: f32, y: f32, t: &str) {
    tx(p, x, y, t, 13., false, TEXT)
}
fn parse_hex(s: &str) -> Option<[u8; 3]> {
    let t = s.trim().trim_start_matches('#');
    if t.len() != 6 || !t.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    Some([
        u8::from_str_radix(&t[0..2], 16).ok()?,
        u8::from_str_radix(&t[2..4], 16).ok()?,
        u8::from_str_radix(&t[4..6], 16).ok()?,
    ])
}
fn color_picker(ui: &mut Ui, r: Rect, id: &str, color: &mut [u8; 3]) -> bool {
    card(ui.painter(), r.expand(1.0), 6, INPUT, LINE);
    let mut u = ui.new_child(
        UiBuilder::new()
            .id_salt(id)
            .max_rect(r)
            .layout(Layout::left_to_right(Align::Center)),
    );
    u.spacing_mut().interact_size = r.size();
    u.color_edit_button_srgb(color)
        .on_hover_text("Własny kolor")
        .changed()
}
fn target_chip(ui: &mut Ui, r: Rect, id: impl std::hash::Hash, text: &str, on: bool) -> bool {
    let a = hit(ui, r, id);
    let bg = if on {
        ACTIVE
    } else if a.hovered() {
        HOVER
    } else {
        INPUT
    };
    card(ui.painter(), r, 11, bg, if on { ACC } else { LINE });
    if on {
        glyph(ui.painter(), r.left_center() + vec2(15., 0.), "check", ACC);
    }
    tx(
        ui.painter(),
        r.left() + if on { 28. } else { 14. },
        r.center().y,
        text,
        12.5,
        on,
        if on { FG } else { MUTE },
    );
    a.clicked()
}

impl Studio {
    pub fn editor(&mut self, ui: &mut Ui) {
        let r = ui.max_rect();
        let (w, h) = (r.width(), r.height());
        let p = ui.painter().clone();
        p.rect_filled(r, 0, BG);

        if self.full {
            draw_bubbles(&p, r);
            self.stage(ui, r);
            return;
        }

        // Dekoracyjne bąbelki TurboTorrenta na dole tła (za kartami i nad paskiem statusu).
        draw_bubbles(&p, rc(0., 0., w, h - STATUS_H));

        let project_title = if self.doc.style.app.is_empty() {
            "Bez nazwy"
        } else {
            &self.doc.style.app
        };
        let update_badge = self.latest_update.as_ref().map(|u| u.latest.as_str());
        if window_bar(
            ui,
            rc(0., 0., w, WIN_BAR_H),
            &self.logo,
            project_title,
            self.doc.style.demo,
            self.dirty,
            update_badge,
        ) {
            if let Some(info) = self.latest_update.clone() {
                self.popup = Some(Popup::Update(info));
            } else {
                self.start_update_check(ui.ctx(), true);
            }
        }
        self.bar(ui, w);

        let pad = 16.;
        let gap = 14.;
        let l = (w * 0.215).clamp(242., 296.).round();
        let right = (w * 0.244).clamp(284., 336.).round();
        let top = WIN_BAR_H + 54.;
        let work_h = (h - STATUS_H - 12. - top).max(160.);
        let a = rc(pad, top, l, work_h);
        let b = rc(w - pad - right, top, right, work_h);
        let stage_r = rc(
            pad + l + gap,
            top,
            (w - pad * 2. - l - right - gap * 2.).max(160.),
            work_h,
        );

        card(&p, a, 16, PANEL, LINE);
        card(&p, b, 16, PANEL, LINE);
        scroll(ui, a, "materials", |ui, x, y, w| {
            self.sources(ui, x, y, w, a.height())
        });
        let id = match self.view {
            View::Icon => "icon-side",
            View::Banner => "banner-side",
            View::Shot => "shot-side",
        };
        scroll(ui, b, id, |ui, x, y, w| self.controls(ui, x, y, w));
        self.stage(ui, stage_r);
        self.status_bar(ui, rc(0., h - STATUS_H, w, STATUS_H));
    }
    fn status_bar(&self, ui: &mut Ui, r: Rect) {
        let p = ui.painter().clone();
        p.rect_filled(r, 0, BG);
        hr(&p, r.left(), r.top() + 0.5, r.width());
        let dot_col = if self.dirty {
            col(0xFFD166)
        } else if self.doc.shots.is_empty() && self.doc.watch_shots.is_empty() {
            MUTE
        } else {
            ACC
        };
        p.circle_filled(pos2(r.left() + 20., r.center().y), 4.0, dot_col);
        let (dim_w, dim_h) = match self.view {
            View::Shot => self.target.size(&self.doc.style),
            View::Banner => (1024, 500),
            View::Icon => (512, 512),
        };
        let state_txt = if self.dirty {
            "Niezapisane zmiany"
        } else if self.doc.style.demo {
            "Przykład"
        } else {
            "Zapisano"
        };
        let left = format!(
            "{state_txt}   •   Zrzuty: {}/8   •   Wear OS: {}/8   •   Szablon: {}   •   {dim_w} × {dim_h} px",
            self.doc.shots.len(),
            self.doc.watch_shots.len(),
            NAMES[self.doc.style.template.min(NAMES.len() - 1)],
        );
        tx(&p, r.left() + 33., r.center().y, &left, 11.5, false, MUTE);
        let export_count = crate::export::items(&self.doc).len();
        end(
            &p,
            r.right() - 20.,
            r.center().y,
            &format!("Do eksportu: {export_count} PNG"),
            12.,
            true,
            FG,
        );
    }
    fn bar(&mut self, ui: &mut Ui, w: f32) {
        let y0 = WIN_BAR_H;
        let cy = y0 + 27.;
        let ctx = ui.ctx().clone();
        let by = cy - 20.;

        // Lewa strona: przycisk sprawdzania aktualizacji na GitHub (nagłówek marki jest teraz w pasku okna jak w TurboTorrent).
        let upd_label = if let Some(ref u) = self.latest_update {
            format!("Aktualizuj ({})", u.latest)
        } else if self.update_rx.is_some() {
            "Sprawdzanie…".into()
        } else {
            "Sprawdź aktualizacje".into()
        };
        let upd_w = if self.latest_update.is_some() {
            174.
        } else {
            188.
        };
        if button(
            ui,
            rc(16., by + 3., upd_w, 34.),
            "check-updates",
            &upd_label,
            "replace",
            self.latest_update.is_some(),
        )
        .on_hover_text("Sprawdź i zainstaluj aktualizację w aplikacji")
        .clicked()
        {
            if let Some(info) = self.latest_update.clone() {
                self.popup = Some(Popup::Update(info));
            } else {
                self.start_update_check(&ctx, true);
            }
        }

        let x = w - 506.;
        if button(ui, rc(x, by, 94., 40.), "new", "Nowy", "add", false)
            .on_hover_text("Nowy projekt   Ctrl+N")
            .clicked()
        {
            self.change(&ctx, Action::New)
        }
        if button(
            ui,
            rc(x + 102., by, 104., 40.),
            "open",
            "Otwórz",
            "folder",
            false,
        )
        .on_hover_text("Otwórz projekt   Ctrl+O")
        .clicked()
        {
            self.change(&ctx, Action::Open(None))
        }
        if button(
            ui,
            rc(x + 214., by, 104., 40.),
            "save",
            "Zapisz",
            "save",
            false,
        )
        .on_hover_text("Zapisz   Ctrl+S     •     Zapisz jako   Ctrl+Shift+S")
        .clicked()
        {
            if let Err(e) = self.save(ctx.input(|i| i.modifiers.shift)) {
                self.popup = Some(Popup::Error(e))
            }
        }
        if button(
            ui,
            rc(w - 178., by, 162., 40.),
            "export",
            "Eksportuj PNG",
            "out",
            true,
        )
        .on_hover_text("Eksportuj paczkę grafik   Ctrl+E")
        .clicked()
        {
            self.popup = Some(Popup::Export(false))
        }
    }
    fn thumbnail(&mut self, ui: &mut Ui, src: &Source, r: Rect, rad: u8) {
        let tex = self.thumb.entry(src.id).or_insert_with(|| {
            let k = 160. / src.img.height().max(src.img.width()) as f32;
            let mut c = Canvas::new(src.img.width(), src.img.height(), k);
            c.picture(&src.img, 0., 0., c.w, c.h, 0., true);
            texture(ui.ctx(), "miniatura", &c.p)
        });
        let size = tex.size_vec2();
        let factor = (r.width() / size.x).min(r.height() / size.y);
        show_image(
            ui,
            tex,
            Rect::from_center_size(r.center(), size * factor),
            rad,
        );
    }
    fn sources(&mut self, ui: &mut Ui, x: f32, mut y: f32, w: f32, h: f32) -> f32 {
        let p = ui.painter().clone();
        let top = y;
        heading(&p, x, y + 10., "Aplikacja");
        y += 32.;
        let r = rc(x, y, 56., 56.);
        self.icon_zone = r;
        let icon = self.doc.icon.clone();
        let hit_icon = hit(ui, r, "iconfile").on_hover_text("Wybierz ikonę aplikacji");
        if let Some(ic) = &icon {
            self.thumbnail(ui, ic, r, 13)
        } else {
            card(&p, r, 12, INPUT, LINE);
            glyph(&p, r.center(), "add", ACC)
        }
        tx(&p, x + 70., y + 12., "Ikona aplikacji", 14., true, FG);
        let change = hit(ui, rc(x + 68., y + 22., w - 68., 32.), "change-icon");
        tx(
            &p,
            x + 70.,
            y + 38.,
            if icon.is_some() {
                "Zmień ikonę"
            } else {
                "Dodaj ikonę"
            },
            12.5,
            true,
            ACC,
        );
        if icon.is_some()
            && small(
                ui,
                rc(x + w - 24., y, 24., 24.),
                "remove-i",
                "close",
                "Usuń ikonę",
            )
        {
            self.doc.icon = None;
            self.dirty = true
        }
        if hit_icon.clicked() || change.clicked() {
            self.pick(Import::Icon)
        }
        y += 66.;
        label(&p, x, y + 6., "Nazwa aplikacji");
        y += 22.;
        self.dirty |= edit(
            ui,
            rc(x, y, w, 40.),
            "appname",
            &mut self.doc.style.app,
            "Wpisz nazwę",
            80,
        );
        y += 50.;
        hr(&p, x, y, w);
        y += 22.;

        let watch_list = self.view == View::Shot && self.target == Target::Watch;
        if watch_list {
            heading(&p, x, y, "Zrzuty Wear OS");
            end(
                &p,
                x + w,
                y,
                &format!("{} / 8", self.doc.watch_shots.len()),
                13.,
                true,
                MUTE,
            );
            y += 26.;
            let mut move_to = None;
            for i in 0..self.doc.watch_shots.len() {
                let src = self.doc.watch_shots[i].clone();
                let active = self.watch_idx == i;
                let r = rc(x, y, w, 72.);
                let ok = src.square() && src.opaque();
                let a = hit(ui, rc(x, y, w - 31., 72.), ("wshot", src.id)).on_hover_text(format!(
                    "{}   •   {} px",
                    src.name,
                    src.size()
                ));
                if a.clicked() {
                    self.watch_idx = i;
                }
                let bg = if active {
                    ACTIVE
                } else if a.hovered() {
                    HOVER
                } else {
                    TILE
                };
                let border = if active {
                    ACC
                } else if !ok {
                    col(0xffb193)
                } else {
                    LINE
                };
                card(&p, r, 14, bg, border);
                self.thumbnail(ui, &src, rc(x + 10., y + 10., 52., 52.), 8);
                tx(
                    &p,
                    x + 72.,
                    y + 25.,
                    &cut(&p, &src.name, w - 106., 13., true),
                    13.,
                    true,
                    if active { ACC } else { FG },
                );
                tx(
                    &p,
                    x + 72.,
                    y + 47.,
                    &if ok {
                        format!("{:02}   /   {} px", i + 1, src.size())
                    } else {
                        "Wymagany kwadrat bez alfy".into()
                    },
                    11.5,
                    false,
                    if ok { MUTE } else { col(0xffb193) },
                );
                if i > 0
                    && small(
                        ui,
                        rc(x + w - 30., y + 8., 24., 26.),
                        ("wup", i),
                        "up",
                        "Przesuń wyżej",
                    )
                {
                    move_to = Some((i, i - 1));
                }
                if i + 1 < self.doc.watch_shots.len()
                    && small(
                        ui,
                        rc(x + w - 30., y + 38., 24., 26.),
                        ("wdown", i),
                        "down",
                        "Przesuń niżej",
                    )
                {
                    move_to = Some((i, i + 1));
                }
                y += 81.;
            }
            if let Some((a, b)) = move_to {
                self.doc.swap_watch(a, b);
                self.watch_idx = b;
                self.dirty = true;
            }
            if self.doc.watch_shots.len() < 8 {
                y += 4.;
                let r = rc(x, y, w, 46.);
                let a = hit(ui, r, "addwatch");
                card(
                    &p,
                    r,
                    12,
                    if a.hovered() { ACTIVE } else { INPUT },
                    if a.hovered() { ACC } else { LINE },
                );
                glyph(&p, r.center() - vec2(74., 0.), "add", ACC);
                center(
                    &p,
                    r.center() + vec2(11., 0.),
                    "Dodaj zrzuty zegarka",
                    13.,
                    true,
                    FG,
                );
                if a.clicked() {
                    self.pick(Import::WatchShots)
                }
                y += 60.;
                y = para(
                    ui,
                    x,
                    y,
                    w,
                    "Osobna lista dla Wear OS (kwadratowe pliki PNG/JPG bez przezroczystości).",
                );
            }
        } else {
            heading(&p, x, y, "Zrzuty ekranu");
            end(
                &p,
                x + w,
                y,
                &format!("{} / 8", self.doc.shots.len()),
                13.,
                true,
                MUTE,
            );
            y += 22.;
            let mut move_to = None;
            for i in 0..self.doc.shots.len() {
                let s = self.doc.shots[i].clone();
                let active = self.idx == i && self.view == View::Shot;
                let r = rc(x, y, w, 80.);
                let a = hit(ui, rc(x, y, w - 31., 80.), ("shot", s.src.id)).on_hover_text(format!(
                    "{}   •   {} px",
                    s.src.name,
                    s.src.size()
                ));
                if a.clicked() {
                    self.idx = i;
                    self.view = View::Shot;
                }
                let bg = if active {
                    ACTIVE
                } else if a.hovered() {
                    HOVER
                } else {
                    TILE
                };
                card(&p, r, 14, bg, if active { ACC } else { LINE });
                let (thumb_src, _) = s.for_target(self.target);
                self.thumbnail(ui, thumb_src, rc(x + 10., y + 9., 35., 62.), 4);
                let text = if s.text.title.trim().is_empty() {
                    &s.src.name
                } else {
                    &s.text.title
                };
                tx(
                    &p,
                    x + 56.,
                    y + 26.,
                    &cut(&p, text, w - 91., 13., true),
                    13.,
                    true,
                    if active { ACC } else { FG },
                );
                let mut badge_extra = String::new();
                if s.tablet.is_some() {
                    badge_extra.push_str("  +Tab");
                }
                if s.laptop.is_some() {
                    badge_extra.push_str("  +Lap");
                }
                let sub_txt = if badge_extra.is_empty() {
                    format!(
                        "{:02}   /   {}",
                        i + 1,
                        cut(&p, &s.src.name, w - 128., 11.5, false)
                    )
                } else {
                    format!("{:02}{badge_extra}", i + 1)
                };
                tx(
                    &p,
                    x + 56.,
                    y + 52.,
                    &sub_txt,
                    11.5,
                    !badge_extra.is_empty(),
                    if badge_extra.is_empty() { MUTE } else { ACC },
                );
                if i > 0
                    && small(
                        ui,
                        rc(x + w - 30., y + 12., 24., 26.),
                        ("up", i),
                        "up",
                        "Przesuń wyżej",
                    )
                {
                    move_to = Some((i, i - 1))
                }
                if i + 1 < self.doc.shots.len()
                    && small(
                        ui,
                        rc(x + w - 30., y + 42., 24., 26.),
                        ("down", i),
                        "down",
                        "Przesuń niżej",
                    )
                {
                    move_to = Some((i, i + 1))
                }
                y += 88.;
            }
            if let Some((a, b)) = move_to {
                self.doc.swap(a, b);
                self.idx = b;
                self.view = View::Shot;
                self.dirty = true;
            }
            if self.doc.shots.len() < 8 {
                y += 4.;
                let r = rc(x, y, w, 44.);
                let a = hit(ui, r, "addshots");
                card(
                    &p,
                    r,
                    12,
                    if a.hovered() { ACTIVE } else { INPUT },
                    if a.hovered() { ACC } else { LINE },
                );
                glyph(&p, r.center() - vec2(57., 0.), "add", ACC);
                center(
                    &p,
                    r.center() + vec2(11., 0.),
                    "Dodaj zrzuty",
                    13.,
                    true,
                    FG,
                );
                if a.clicked() {
                    self.pick(Import::Shots)
                }
                y += 54.;
                y = para(
                    ui,
                    x,
                    y,
                    w,
                    "Możesz też przeciągnąć pliki PNG, JPG lub WebP do okna.",
                );
            }
            if !self.doc.shots.is_empty() {
                y += 8.;
                let b = rc(x, y, w, 32.);
                let a = hit(ui, b, "captions")
                    .on_hover_text("Wklej wiele podpisów jednocześnie   Ctrl+T");
                if a.hovered() {
                    p.rect_filled(b, 9, HOVER);
                }
                center(&p, b.center(), "Edytuj wszystkie podpisy", 12.5, true, ACC);
                if a.clicked() {
                    self.captions();
                }
                y += 34.;
            }
        }

        y = (y + 12.).max(top + h - 126.);
        if self.doc.style.demo {
            card(&p, rc(x, y, w, 86.), 14, TILE, LINE);
            tx(&p, x + 14., y + 20., "Projekt przykładowy", 13., true, FG);
            y = para(
                ui,
                x + 14.,
                y + 37.,
                w - 28.,
                "Dodanie własnych plików zastąpi przykładowe obrazy i podpisy.",
            )
            .max(y + 82.);
        } else {
            if button(
                ui,
                rc(x, y, w, 36.),
                "demo",
                "Otwórz przykład",
                "image",
                false,
            )
            .clicked()
            {
                self.change(ui.ctx(), Action::Sample)
            }
            y += 38.;
        }
        y
    }
    fn stage(&mut self, ui: &mut Ui, r: Rect) {
        let p = ui.painter().with_clip_rect(r);
        let mid = r.center().x;
        let width = (r.width() - 96.).min(352.);
        let tabs = rc(mid - width / 2., r.top() + 6., width, 42.);
        card(&p, tabs, 14, PANEL, LINE);
        let tw = (width - 8.) / 3.;
        for (i, (v, name, ico)) in [
            (View::Shot, "Zrzuty", "screen"),
            (View::Banner, "Baner", "image"),
            (View::Icon, "Ikona", "icon"),
        ]
        .iter()
        .enumerate()
        {
            let t = rc(tabs.left() + 4. + i as f32 * tw, tabs.top() + 4., tw, 34.);
            let a = hit(ui, t, ("view", i));
            if a.clicked() {
                self.view = *v
            }
            let on = self.view == *v;
            if on {
                card(&p, t, 10, ACTIVE, ACC);
            } else if a.hovered() {
                p.rect_filled(t, 10, HOVER);
            }
            if tw > 84. {
                glyph(
                    &p,
                    t.center() - vec2(27., 0.),
                    ico,
                    if on { ACC } else { MUTE },
                );
            }
            center(
                &p,
                t.center() + vec2(if tw > 84. { 11. } else { 0. }, 0.),
                name,
                13.,
                true,
                if on { FG } else { MUTE },
            );
        }

        // Pasek podglądu urządzeń dla widoku zrzutów.
        let top_offset = if self.view == View::Shot {
            let dw = (r.width() - 40.).min(416.);
            let bar = rc(mid - dw / 2., r.top() + 58., dw, 36.);
            card(&p, bar, 12, PANEL, LINE);
            let sw = (dw - 8.) / 4.;
            for (i, t) in Target::ALL.iter().enumerate() {
                let b = rc(bar.left() + 4. + i as f32 * sw, bar.top() + 4., sw, 28.);
                let a = hit(ui, b, ("preview-target", i));
                if a.clicked() {
                    self.target = *t;
                }
                let active = self.target == *t;
                let enabled = self.doc.style.targets.get(*t);
                if active {
                    card(&p, b, 9, ACTIVE, ACC);
                } else if a.hovered() {
                    p.rect_filled(b, 9, HOVER);
                }
                let dot_c = if enabled { ACC } else { col(0x475A3C) };
                if sw > 72. {
                    p.circle_filled(b.left_center() + vec2(11., 0.), 3., dot_c);
                }
                center(
                    &p,
                    b.center() + vec2(if sw > 72. { 4. } else { 0. }, 0.),
                    t.label(),
                    12.,
                    active,
                    if active {
                        FG
                    } else if enabled {
                        TEXT
                    } else {
                        MUTE
                    },
                );
            }
            106.
        } else {
            70.
        };

        if small(
            ui,
            rc(r.right() - 40., r.top() + 10., 34., 34.),
            "expand",
            if self.full { "close" } else { "expand" },
            if self.full {
                "Zamknij podgląd (Esc)"
            } else {
                "Powiększ podgląd"
            },
        ) {
            self.full = !self.full
        }

        let active_idx = if self.view == View::Shot && self.target == Target::Watch {
            self.watch_idx
        } else {
            self.idx
        };
        let active_text = if self.view == View::Shot && self.target == Target::Watch {
            CopyText::default()
        } else {
            self.doc
                .shots
                .get(self.idx)
                .map(|s| s.text.clone())
                .unwrap_or_default()
        };
        let key = Key(
            self.doc.style.clone(),
            self.view,
            self.target,
            active_idx,
            self.doc.all_sources().map(|s| s.id).collect(),
            active_text,
        );
        if self.preview.as_ref().map(|v| &v.0) != Some(&key) {
            let scale = if self.view == View::Shot && self.target != Target::Watch {
                0.625
            } else {
                1.
            };
            let img = render::render(&self.doc, self.view, self.target, active_idx, scale, false)
                .map(|pm| texture(ui.ctx(), "podgląd", &pm));
            self.preview = Some((key, img))
        }
        let (w, h) = match self.view {
            View::Shot => self.target.size(&self.doc.style),
            View::Icon => (512, 512),
            View::Banner => (1024, 500),
        };
        let avail = (r.height() - top_offset - 59.).max(80.);
        let count = if self.view == View::Shot {
            if self.target == Target::Watch {
                self.doc.watch_shots.len()
            } else {
                self.doc.shots.len()
            }
        } else {
            0
        };
        let many = count > 1;
        let sides = if many && w < h { 112. } else { 48. };
        let factor = (avail / h as f32)
            .min((r.width() - sides) / w as f32)
            .min(1.3);
        let size = vec2(w as f32 * factor, h as f32 * factor);
        let poster = Rect::from_center_size(pos2(mid, r.top() + top_offset + avail / 2.), size);
        if let Some(tex) = self.preview.as_ref().and_then(|v| v.1.as_ref()) {
            for i in (0..10).rev() {
                p.rect_filled(
                    poster.expand(i as f32 * 1.6).translate(vec2(0., 7.)),
                    6,
                    Color32::from_black_alpha(9),
                );
            }
            if self.view == View::Icon {
                p.rect_filled(poster, 0, col(0x393a42));
                let tile = size.x / 24.;
                for i in 0..24 {
                    for j in 0..24 {
                        if (i + j) % 2 == 0 {
                            p.rect_filled(
                                rc(
                                    poster.left() + tile * i as f32,
                                    poster.top() + tile * j as f32,
                                    tile,
                                    tile,
                                ),
                                0,
                                col(0x2f3036),
                            );
                        }
                    }
                }
            }
            show_image(ui, tex, poster, if self.view == View::Icon { 0 } else { 3 });
            let bottom = r.bottom() - 29.;
            let extra = if self.view == View::Shot
                && matches!(self.target, Target::Tablet | Target::Laptop)
            {
                let has_own = self
                    .doc
                    .shots
                    .get(self.idx)
                    .is_some_and(|s| s.override_ref(self.target).is_some());
                if has_own {
                    "   ·   Własny zrzut"
                } else {
                    "   ·   Auto z telefonu"
                }
            } else if self.view == View::Shot && !self.doc.style.targets.get(self.target) {
                "   ·   Wyłączony w eksporcie"
            } else {
                ""
            };
            let msg = format!("{w} × {h} px   ·   PNG{extra}");
            let msg_w = p
                .layout_no_wrap(msg.clone(), font(12., false), MUTE)
                .size()
                .x;
            center(&p, pos2(mid, bottom), &msg, 12., false, MUTE);
            if many {
                let nav_dx = (msg_w * 0.5 + 32.).max(112.).min(r.width() * 0.5 - 26.);
                for sign in [-1, 1] {
                    let center = if w < h {
                        pos2(
                            mid + (poster.width() / 2. + 34.) * sign as f32,
                            poster.center().y,
                        )
                    } else {
                        pos2(mid + nav_dx * sign as f32, bottom)
                    };
                    let b = Rect::from_center_size(center, vec2(37., 37.));
                    let a = hit(ui, b, ("nav", sign));
                    card(
                        &p,
                        b,
                        12,
                        if a.hovered() { ACTIVE } else { PANEL },
                        if a.hovered() { ACC } else { LINE },
                    );
                    glyph(&p, center, if sign > 0 { "right" } else { "left" }, FG);
                    if a.clicked() {
                        self.switch(sign)
                    }
                }
            }
        } else {
            let is_icon = self.view == View::Icon;
            let is_watch = self.view == View::Shot && self.target == Target::Watch;
            let watch_bad = is_watch && !self.doc.watch_shots.is_empty();
            let text = if watch_bad {
                "Potrzebny kwadratowy zrzut"
            } else if is_watch {
                "Dodaj zrzuty Wear OS"
            } else if is_icon {
                "Dodaj ikonę aplikacji"
            } else if self.view == View::Banner {
                "Wpisz nazwę aplikacji"
            } else {
                "Dodaj pierwszy zrzut"
            };
            let c = poster.center();
            glyph(&p, c - vec2(0., 75.), "image", ACC);
            center(&p, c - vec2(0., 30.), text, 21., true, FG);
            if self.view != View::Banner
                && button(
                    ui,
                    Rect::from_center_size(c + vec2(0., 30.), vec2(196., 42.)),
                    "empty",
                    "Wybierz plik",
                    "folder",
                    true,
                )
                .clicked()
            {
                self.pick(if watch_bad {
                    Import::Replace
                } else if is_watch {
                    Import::WatchShots
                } else if is_icon {
                    Import::Icon
                } else {
                    Import::Shots
                })
            }
        }
    }
    fn controls(&mut self, ui: &mut Ui, x: f32, mut y: f32, w: f32) -> f32 {
        let p = ui.painter().clone();
        let before = self.doc.style.clone();
        let top = y;
        match self.view {
            View::Icon => {
                heading(&p, x, y + 10., "Ikona");
                end(&p, x + w, y + 10., "512 × 512", 12., true, MUTE);
                y = para(
                    ui,
                    x,
                    y + 44.,
                    w,
                    "Program dopasuje ikonę bez rozciągania i zachowa przezroczystość. Google Play sam zaokrągli rogi.",
                );
                y += 22.;
                if button(
                    ui,
                    rc(x, y, w, 40.),
                    "choose-icon",
                    "Wybierz ikonę",
                    "folder",
                    false,
                )
                .clicked()
                {
                    self.pick(Import::Icon)
                }
                y += 60.;
                if let Some(ic) = &self.doc.icon {
                    label(&p, x, y, "Oryginał");
                    end(&p, x + w, y, &ic.size(), 13., false, TEXT);
                    y += 25.;
                    if ic.img.width().min(ic.img.height()) < 512 {
                        y = para(
                            ui,
                            x,
                            y,
                            w,
                            "Mała rozdzielczość źródłowa. Po powiększeniu ikona może stracić ostrość.",
                        ) + 18.;
                    }
                }
                hr(&p, x, y, w);
                y += 30.;
                label(&p, x, y, "Margines");
                let r = rc(x, y + 15., w, 30.);
                let mut u = ui.new_child(UiBuilder::new().max_rect(r));
                u.spacing_mut().slider_width = w - 66.;
                u.add(Slider::new(&mut self.doc.style.icon_margin, 0..=35).suffix(" %"));
                y += 64.;
                let mut bg = self.doc.style.icon_bg.is_some();
                toggle(ui, rc(x, y, w, 32.), "icon-bg", "Jednolite tło", &mut bg);
                if bg {
                    let mut color = self.doc.style.icon_bg.unwrap_or([255; 3]);
                    let packed = draw::pack(color);
                    if packed != self.icon_hex_last {
                        self.icon_hex_last = packed;
                        self.icon_hex_text = format!("#{packed:06X}");
                    }
                    y += 44.;
                    label(&p, x, y, "Kolor tła");
                    y += 16.;
                    color_picker(ui, rc(x, y, 36., 32.), "icon-color", &mut color);
                    if edit(
                        ui,
                        rc(x + 44., y, (w - 144.).max(72.), 32.),
                        "icon-hex",
                        &mut self.icon_hex_text,
                        "#RRGGBB",
                        7,
                    ) {
                        if let Some(rgb) = parse_hex(&self.icon_hex_text) {
                            color = rgb;
                            self.icon_hex_last = draw::pack(rgb);
                        }
                    }
                    let picking = matches!(self.pick_rx, Some((PickTarget::IconBg, _)));
                    if button(
                        ui,
                        rc(x + w - 92., y, 92., 32.),
                        "icon-pipette",
                        if picking { "Czekam…" } else { "Pipeta" },
                        "pipette",
                        picking,
                    )
                    .on_hover_text("Pobierz kolor z dowolnego miejsca na ekranie")
                    .clicked()
                    {
                        self.start_eyedropper(ui.ctx(), PickTarget::IconBg);
                    }
                    self.doc.style.icon_bg = Some(color);
                    y += 4.;
                } else {
                    self.doc.style.icon_bg = None
                }
                self.dirty |= before != self.doc.style;
                return y + 48.;
            }
            View::Banner => {
                heading(&p, x, y + 10., "Baner");
                end(&p, x + w, y + 10., "1024 × 500", 12., true, MUTE);
                y += 48.;
                label(&p, x, y, "Podpis pod nazwą aplikacji");
                y += 16.;
                edit(
                    ui,
                    rc(x, y, w, 40.),
                    "slogan",
                    &mut self.doc.style.slogan,
                    "Co wyróżnia aplikację?",
                    140,
                );
                y += 54.;
                toggle(
                    ui,
                    rc(x, y, w, 32.),
                    "bannershot",
                    "Pokaż ekran aplikacji",
                    &mut self.doc.style.banner_image,
                );
                y += 42.;
                if self.doc.style.banner_image && !self.doc.shots.is_empty() {
                    let labels: Vec<_> =
                        (1..=self.doc.shots.len()).map(|i| i.to_string()).collect();
                    self.doc.style.banner_index = segments(
                        ui,
                        rc(x, y, w, 38.),
                        "ban-index",
                        &labels.iter().map(|s| s.as_str()).collect::<Vec<_>>(),
                        self.doc.style.banner_index,
                    );
                    y += 54.
                }
            }
            View::Shot => {
                heading(&p, x, y + 10., "Eksportuj na urządzenia");
                y += 34.;
                let hw = (w - 8.) / 2.;
                for (i, t) in Target::ALL.iter().enumerate() {
                    let col_i = (i % 2) as f32;
                    let row_i = (i / 2) as f32;
                    let r = rc(x + col_i * (hw + 8.), y + row_i * 40., hw, 33.);
                    if target_chip(
                        ui,
                        r,
                        ("side-target", i),
                        t.label(),
                        self.doc.style.targets.get(*t),
                    ) {
                        self.doc.style.targets.toggle(*t);
                    }
                }
                y += 88.;
                hr(&p, x, y, w);
                y += 26.;

                let has_item = if self.target == Target::Watch {
                    !self.doc.watch_shots.is_empty()
                } else {
                    !self.doc.shots.is_empty()
                };
                heading(
                    &p,
                    x,
                    y,
                    if self.target == Target::Watch {
                        "Wear OS"
                    } else {
                        self.target.label()
                    },
                );
                if has_item {
                    if small(
                        ui,
                        rc(x + w - 60., y - 14., 28., 28.),
                        "replace",
                        "replace",
                        "Podmień obraz",
                    ) {
                        self.pick(Import::Replace)
                    }
                    if small(
                        ui,
                        rc(x + w - 28., y - 14., 28., 28.),
                        "trash",
                        "trash",
                        "Usuń ten zrzut",
                    ) {
                        if self.target == Target::Watch {
                            self.doc.remove_watch(self.watch_idx);
                            self.watch_idx = self
                                .watch_idx
                                .min(self.doc.watch_shots.len().saturating_sub(1));
                        } else {
                            self.doc.remove(self.idx);
                            self.idx = self.idx.min(self.doc.shots.len().saturating_sub(1));
                        }
                        self.dirty = true;
                    }
                }
                y += 28.;

                match self.target {
                    Target::Watch => {
                        y = para(
                            ui,
                            x,
                            y,
                            w,
                            "Wczytaj kwadratowe, nieprzezroczyste zrzuty zegarka. Trafią do podfolderu wear-os/ jako 512 × 512 bez ramek i napisów.",
                        );
                        y += 18.;
                        if button(
                            ui,
                            rc(x, y, w, 38.),
                            "watch-add-btn",
                            "Dodaj zrzuty Wear OS",
                            "folder",
                            false,
                        )
                        .clicked()
                        {
                            self.pick(Import::WatchShots);
                        }
                        self.dirty |= before != self.doc.style;
                        return y + 58.;
                    }
                    Target::Phone => {
                        toggle(
                            ui,
                            rc(x, y, w, 28.),
                            "phone-land",
                            "Poziomy telefon (1920 × 1080)",
                            &mut self.doc.style.phone_landscape,
                        );
                        y += 40.;
                    }
                    Target::Tablet | Target::Laptop => {
                        if self.target == Target::Tablet {
                            toggle(
                                ui,
                                rc(x, y, w, 28.),
                                "tab-port",
                                "Pionowy tablet (1200 × 1920)",
                                &mut self.doc.style.tablet_portrait,
                            );
                            y += 38.;
                        }
                        if let Some(shot) = self.doc.shots.get(self.idx) {
                            let own = shot.override_ref(self.target).cloned();
                            let card_r = rc(x, y, w, if own.is_some() { 64. } else { 78. });
                            card(&p, card_r, 12, INPUT, LINE);
                            if let Some(src) = own {
                                tx(
                                    &p,
                                    x + 12.,
                                    y + 21.,
                                    &cut(&p, &src.name, w - 76., 12.5, true),
                                    12.5,
                                    true,
                                    ACC,
                                );
                                tx(
                                    &p,
                                    x + 12.,
                                    y + 43.,
                                    &format!("Własny zrzut • {} px", src.size()),
                                    11.5,
                                    false,
                                    MUTE,
                                );
                                if small(
                                    ui,
                                    rc(x + w - 60., y + 18., 26., 26.),
                                    "ovr-rep",
                                    "replace",
                                    "Podmień własny zrzut",
                                ) {
                                    self.pick(Import::TargetOverride(self.target));
                                }
                                if small(
                                    ui,
                                    rc(x + w - 30., y + 18., 26., 26.),
                                    "ovr-clr",
                                    "close",
                                    "Wróć do zrzutu z telefonu",
                                ) {
                                    if let Some(s) = self.doc.shots.get_mut(self.idx) {
                                        s.set_override(self.target, None);
                                        self.dirty = true;
                                    }
                                }
                                y += 78.;
                            } else {
                                tx(
                                    &p,
                                    x + 12.,
                                    y + 20.,
                                    "Używa zrzutu z telefonu (auto)",
                                    12.,
                                    false,
                                    TEXT,
                                );
                                if button(
                                    ui,
                                    rc(x + 10., y + 36., w - 20., 32.),
                                    "ovr-add",
                                    &format!("Wgraj zrzut ({})", self.target.label()),
                                    "folder",
                                    false,
                                )
                                .clicked()
                                {
                                    self.pick(Import::TargetOverride(self.target));
                                }
                                y += 92.;
                            }
                        }
                    }
                }

                if let Some(shot) = self.doc.shots.get_mut(self.idx) {
                    label(&p, x, y, "Nagłówek");
                    y += 15.;
                    self.dirty |= edit(
                        ui,
                        rc(x, y, w, 40.),
                        ("header", shot.src.id),
                        &mut shot.text.title,
                        "Np. Wszystko pod ręką",
                        80,
                    );
                    y += 60.;
                    label(&p, x, y, "Podpis");
                    end(&p, x + w, y, "Opcjonalnie", 11.5, false, MUTE);
                    y += 15.;
                    self.dirty |= edit(
                        ui,
                        rc(x, y, w, 40.),
                        ("caption", shot.src.id),
                        &mut shot.text.sub,
                        "Opisz funkcję aplikacji",
                        140,
                    );
                    y += 60.;
                } else {
                    y = para(
                        ui,
                        x,
                        y,
                        w,
                        "Po dodaniu zrzutu możesz wpisać jego nagłówek i podpis.",
                    ) + 18.;
                }
            }
        }
        hr(&p, x, y, w);
        y += 31.;
        heading(&p, x, y, "Szablon");
        end(
            &p,
            x + w,
            y,
            &format!("{} styli", NAMES.len()),
            12.,
            false,
            MUTE,
        );
        y += 25.;
        let cw = ((w - 20.) / 3.).floor();
        let th = if ui.clip_rect().height() < 770. {
            75.
        } else {
            93.
        };
        let show_all_tpl = self.templates_expanded;
        let visible_tpl = if show_all_tpl { NAMES.len() } else { 6 };
        for (i, name) in NAMES.iter().take(visible_tpl).enumerate() {
            let r = rc(
                x + (i % 3) as f32 * (cw + 10.),
                y + (i / 3) as f32 * (th + 11.),
                cw,
                th,
            );
            let a = hit(ui, r, ("template", i));
            let active = self.doc.style.template == i;
            let bg = if active {
                ACTIVE
            } else if a.hovered() {
                HOVER
            } else {
                TILE
            };
            card(&p, r, 12, bg, if active { ACC } else { LINE });
            let t = rc(r.left() + 4., r.top() + 4., cw - 8., th - 30.);
            let mut image = Image::new((self.minis[i].id(), t.size())).corner_radius(6);
            let height = t.height() / t.width() * 1080. / 1920.;
            image = image.uv(rc(0., 0.36 - height * 0.5, 1., height));
            image.paint_at(ui, t);
            center(
                &p,
                r.center_bottom() - vec2(0., 13.),
                name,
                11.8,
                true,
                if active { ACC } else { TEXT },
            );
            if active {
                let pos = t.right_top() + vec2(-10., 10.);
                p.circle_filled(pos, 8., ACC);
                glyph(&p, pos, "check", BLACK)
            }
            if a.clicked() {
                self.doc.style.template = i;
                self.doc.style.color = None
            }
        }
        let tpl_rows = visible_tpl.div_ceil(3) as f32;
        y += tpl_rows * (th + 11.) + 2.;
        let more_r = rc(x, y, w, 30.);
        let more_label = if show_all_tpl {
            "Zwiń do 6 podstawowych styli".to_string()
        } else if self.doc.style.template >= 6 {
            format!(
                "Pokaż {} styli (aktywny: {})",
                NAMES.len(),
                NAMES[self.doc.style.template]
            )
        } else {
            format!("Pokaż wszystkie {} styli", NAMES.len())
        };
        let more_ico = if show_all_tpl { "up" } else { "down" };
        if button(ui, more_r, "tpl-more", &more_label, more_ico, false).clicked() {
            self.templates_expanded = !self.templates_expanded;
        }
        y += 46.;
        label(&p, x, y, "Kolor tła");
        if let Some(src) = &self.doc.icon {
            let a = hit(ui, rc(x + w - 143., y - 10., 66., 23.), "auto-color")
                .on_hover_text("Wybierz kolor przewodni z ikony");
            end(
                &p,
                x + w - 81.,
                y,
                "Z ikony",
                12.,
                true,
                if a.hovered() { FG } else { ACC },
            );
            if a.clicked() {
                self.doc.style.color = Some(render::accent(&src.img))
            }
        }
        let a = hit(ui, rc(x + w - 75., y - 10., 75., 23.), "resetcolor");
        end(
            &p,
            x + w,
            y,
            "Domyślny",
            12.,
            false,
            if a.hovered() { ACC } else { MUTE },
        );
        if a.clicked() {
            self.doc.style.color = None
        }
        y += 27.;
        let per_row = 8usize;
        let dx = (w - 24.) / (per_row - 1) as f32;
        for (i, &c) in COLORS.iter().enumerate() {
            let row = (i / per_row) as f32;
            let col_i = (i % per_row) as f32;
            let at = pos2(x + 12. + dx * col_i, y + row * 28.);
            let a = hit(ui, Rect::from_center_size(at, vec2(25., 25.)), ("color", i));
            p.circle_filled(at, 10., col(c));
            p.circle_stroke(at, 10., Stroke::new(1.0_f32, Color32::from_white_alpha(38)));
            if a.hovered() || Some(draw::rgb(c)) == self.doc.style.color {
                p.circle_stroke(at, 12.5, Stroke::new(1.6_f32, FG));
            }
            if a.clicked() {
                self.doc.style.color = Some(draw::rgb(c))
            }
        }
        let swatch_rows = COLORS.len().div_ceil(per_row) as f32;
        y += swatch_rows * 28. - 4.;
        let active_tone = render::tone(&self.doc.style);
        if active_tone != self.hex_last {
            self.hex_last = active_tone;
            self.hex_text = format!("#{active_tone:06X}");
        }
        let mut color = draw::rgb(active_tone);
        if color_picker(ui, rc(x, y, 36., 32.), "custom", &mut color) {
            self.doc.style.color = Some(color);
            self.hex_last = draw::pack(color);
            self.hex_text = format!("#{:06X}", self.hex_last);
        }
        if edit(
            ui,
            rc(x + 44., y, (w - 144.).max(72.), 32.),
            "bg-hex",
            &mut self.hex_text,
            "#RRGGBB",
            7,
        ) {
            if let Some(rgb) = parse_hex(&self.hex_text) {
                self.doc.style.color = Some(rgb);
                self.hex_last = draw::pack(rgb);
            }
        }
        let picking = matches!(self.pick_rx, Some((PickTarget::Background, _)));
        if button(
            ui,
            rc(x + w - 92., y, 92., 32.),
            "bg-pipette",
            if picking { "Czekam…" } else { "Pipeta" },
            "pipette",
            picking,
        )
        .on_hover_text("Pobierz kolor z dowolnego miejsca na ekranie")
        .clicked()
        {
            self.start_eyedropper(ui.ctx(), PickTarget::Background);
        }
        y += 50.;
        label(&p, x, y, "Krój pisma");
        end(
            &p,
            x + w,
            y,
            &format!("{FONT_COUNT} krojów"),
            12.,
            false,
            MUTE,
        );
        y += 16.;
        let fw = ((w - 8.) / 2.).floor();
        let fh = 33.;
        for (i, name) in FONT_NAMES.iter().enumerate() {
            let fr = rc(
                x + (i % 2) as f32 * (fw + 8.),
                y + (i / 2) as f32 * (fh + 6.),
                fw,
                fh,
            );
            let a = hit(ui, fr, ("font-chip", i));
            let active = self.doc.style.font == i;
            let bg = if active {
                ACTIVE
            } else if a.hovered() {
                HOVER
            } else {
                INPUT
            };
            card(&p, fr, 10, bg, if active { ACC } else { LINE });
            let fam = FontId::new(12.5, FontFamily::Name(format!("f-{i}").into()));
            p.text(
                fr.left_center() + vec2(10., 0.),
                Align2::LEFT_CENTER,
                *name,
                fam,
                if active { FG } else { TEXT },
            );
            if active {
                p.circle_filled(fr.right_center() - vec2(11., 0.), 3.5, ACC);
            }
            if a.clicked() {
                self.doc.style.font = i;
            }
        }
        let font_rows = FONT_COUNT.div_ceil(2) as f32;
        y += font_rows * (fh + 6.) + 12.;
        if self.view == View::Shot {
            hr(&p, x, y, w);
            y += 15.;
            toggle(
                ui,
                rc(x, y, w, 29.),
                "frame",
                "Ramka urządzenia",
                &mut self.doc.style.frame,
            );
            y += 37.;
            toggle(
                ui,
                rc(x, y, w, 29.),
                "below",
                "Podpisy na dole / po prawej",
                &mut self.doc.style.below,
            );
            y += 33.;
        }
        self.dirty |= before != self.doc.style;
        y.max(top + 40.)
    }
}
