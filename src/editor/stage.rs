use super::*;
impl Studio {
    pub(super) fn stage(&mut self, ui: &mut Ui, r: Rect) {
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
            if !ui.ctx().wants_keyboard_input() && ui.input(|i| i.key_down(eframe::egui::Key::G)) {
                let pen = Stroke::new(1_f32, Color32::from_white_alpha(190));
                for f in [0.05, 1. / 3., 2. / 3., 0.95] {
                    let q = poster.lerp_inside(vec2(f, f));
                    ui.painter().vline(q.x, poster.y_range(), pen);
                    ui.painter().hline(poster.x_range(), q.y, pen);
                }
            }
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
}
