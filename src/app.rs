use crate::{
    demo,
    dialog::{self, Pick},
    export::{self, Item},
    project::*,
    widgets::*,
};
use eframe::egui::*;
use std::{
    path::PathBuf,
    sync::mpsc::{self, Receiver},
    time::{Duration, Instant},
};

pub enum Action {
    New,
    Sample,
    Open(Option<PathBuf>),
    Close,
}
pub enum Popup {
    Captions(Vec<CopyText>),
    Confirm(Action),
    Export(bool),
    Waiting(Receiver<Res<PathBuf>>),
    Done(PathBuf),
    Update(crate::updater::UpdateInfo),
    Recovery(PathBuf),
    Error(String),
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PickTarget {
    Background,
    IconBg,
}
#[derive(PartialEq)]
pub struct Key(
    pub crate::project::Style,
    pub View,
    pub Target,
    pub usize,
    pub Vec<u64>,
    pub CopyText,
);
use crate::history::*;
pub struct Studio {
    pub tools: crate::workflow::Tools,
    history: History,
    reset_history: bool,
    pub doc: Project,
    pub view: View,
    pub target: Target,
    pub idx: usize,
    pub watch_idx: usize,
    pub dirty: bool,
    pub path: Option<PathBuf>,
    pub popup: Option<Popup>,
    pub note: Option<(Instant, String)>,
    pub full: bool,
    pub logo: TextureHandle,
    pub thumb: std::collections::HashMap<u64, TextureHandle>,
    pub minis: Vec<TextureHandle>,
    pub preview: Option<(Key, Option<TextureHandle>)>,
    pub icon_zone: Rect,
    pub pick_rx: Option<(PickTarget, Receiver<Option<[u8; 3]>>)>,
    pub hex_text: String,
    pub hex_last: u32,
    pub icon_hex_text: String,
    pub icon_hex_last: u32,
    pub templates_expanded: bool,
    pub update_rx: Option<(bool, Receiver<Result<crate::updater::UpdateInfo, String>>)>,
    pub latest_update: Option<crate::updater::UpdateInfo>,
    pub install_rx: Option<Receiver<crate::updater::InstallProgress>>,
    pub install_state: Option<crate::updater::InstallProgress>,
    allow_close: bool,
    splash_start: Option<Instant>,
    chrome_applied: bool,
    live_ui: bool,
    last_ui: Option<crate::workflow::UiState>,
}

impl Studio {
    pub fn new(ctx: &Context) -> Self {
        setup(ctx);
        let doc = demo::sample();
        let mut minis = vec![];
        for i in 0..crate::render::NAMES.len() {
            let mut p = doc.clone();
            p.style.template = i;
            let m = crate::render::render(&p, View::Shot, Target::Phone, 0, 0.16, false).unwrap();
            minis.push(texture(ctx, "szablon", &m))
        }
        let hex_last = crate::render::tone(&doc.style);
        let icon_hex_last = doc.style.icon_bg.map(crate::draw::pack).unwrap_or(0xffffff);
        Self {
            tools: Default::default(),
            history: History::default(),
            reset_history: false,
            doc,
            view: View::Shot,
            target: Target::Phone,
            idx: 0,
            watch_idx: 0,
            dirty: false,
            path: None,
            popup: None,
            note: None,
            full: false,
            logo: logo(ctx),
            thumb: Default::default(),
            minis,
            preview: None,
            icon_zone: Rect::NOTHING,
            pick_rx: None,
            hex_text: format!("#{hex_last:06X}"),
            hex_last,
            icon_hex_text: format!("#{icon_hex_last:06X}"),
            icon_hex_last,
            templates_expanded: false,
            update_rx: None,
            latest_update: None,
            install_rx: None,
            install_state: None,
            allow_close: false,
            splash_start: None,
            chrome_applied: false,
            live_ui: false,
            last_ui: None,
        }
    }
    pub fn start_eyedropper(&mut self, ctx: &Context, target: PickTarget) {
        if self.pick_rx.is_some() {
            return;
        }
        let c = ctx.clone();
        let rx = crate::eyedropper::spawn(move || c.request_repaint());
        self.pick_rx = Some((target, rx));
        self.notice("Kliknij piksel na ekranie (Esc / PPM — anuluj)");
    }
    pub fn start_update_check(&mut self, ctx: &Context, show_modal: bool) {
        if self.update_rx.is_some() {
            return;
        }
        let c = ctx.clone();
        let rx = crate::updater::spawn_check(move || c.request_repaint());
        self.update_rx = Some((show_modal, rx));
        if show_modal {
            self.notice("Sprawdzanie aktualizacji na GitHub…");
        }
    }
    pub fn start_update_install(&mut self, ctx: &Context, info: crate::updater::UpdateInfo) {
        if self.install_rx.is_some() {
            return;
        }
        self.install_state = Some(crate::updater::InstallProgress::Downloading {
            done: 0,
            total: info.asset_size,
        });
        let c = ctx.clone();
        let rx = crate::updater::spawn_install(info, move || c.request_repaint());
        self.install_rx = Some(rx);
    }
    pub fn new_with_splash(ctx: &Context) -> Self {
        let mut s = Self::new(ctx);
        s.live_ui = true;
        s.splash_start = Some(Instant::now());
        if let Some(path) = crate::workflow::latest_recovery() {
            s.popup = Some(Popup::Recovery(path));
        }
        s.start_update_check(ctx, false);
        s
    }
    pub fn notice(&mut self, s: impl Into<String>) {
        self.note = Some((Instant::now(), s.into()))
    }
    fn apply(&mut self, ctx: &Context, act: Action) -> Res<()> {
        let (doc, path) = match act {
            Action::New => (Project::default(), None),
            Action::Sample => (demo::sample(), None),
            Action::Open(path) => {
                let path = if let Some(path) = path {
                    path
                } else if let Some(p) = dialog::pick(Pick::Open)?.pop() {
                    p
                } else {
                    return Ok(());
                };
                (Project::open(&path)?, Some(path))
            }
            Action::Close => {
                self.allow_close = true;
                ctx.send_viewport_cmd(ViewportCommand::Close);
                return Ok(());
            }
        };
        self.target = Target::ALL
            .into_iter()
            .find(|&t| doc.style.targets.get(t))
            .unwrap_or(Target::Phone);
        self.tools = Default::default();
        self.history = History::default();
        self.reset_history = true;
        self.doc = doc;
        self.idx = 0;
        self.watch_idx = 0;
        self.path = path;
        self.dirty = false;
        self.view = View::Shot;
        self.full = false;
        self.note = None;
        self.thumb.clear();
        self.preview = None;
        ctx.memory_mut(|m| m.stop_text_input());
        Ok(())
    }
    pub fn change(&mut self, ctx: &Context, act: Action) {
        if self.dirty {
            self.popup = Some(Popup::Confirm(act))
        } else if let Err(e) = self.apply(ctx, act) {
            self.popup = Some(Popup::Error(e))
        }
    }
    pub fn save(&mut self, as_new: bool) -> Res<bool> {
        let path = if let Some(f) = self.path.as_ref().filter(|_| !as_new) {
            f.clone()
        } else {
            let name = format!("Kadr - {}.kadr", safe_name(&self.doc.style.app));
            let Some(p) = dialog::pick(Pick::Save(&name))?.pop() else {
                return Ok(false);
            };
            let path = with_ext(p.clone());
            if path != p && path.exists() {
                return Err("Taki projekt już istnieje. Wybierz inną nazwę lub wskaż istniejący plik .kadr.".into());
            }
            path
        };
        self.doc.save(&path)?;
        self.history.saved = self.history.current;
        self.history.dragging = false;
        self.dirty = false;
        self.path = Some(path);
        self.notice("Zapisano projekt razem z obrazami");
        Ok(true)
    }
    pub fn import(&mut self, paths: Vec<PathBuf>, kind: Import) {
        let mut errors = vec![];
        let mut added = 0;
        let mut watch_added = 0;
        let mut icon_added = false;
        let mut override_set = None;

        for path in paths {
            let was_demo = self.doc.style.demo;
            let clear_demo = was_demo
                && matches!(
                    kind,
                    Import::Shots | Import::Icon | Import::Auto | Import::WatchShots
                );
            let old = if clear_demo { 0 } else { self.doc.used() };
            let replacing = match kind {
                Import::Icon => self.doc.icon.as_ref(),
                Import::Replace => {
                    if self.view == View::Shot && self.target == Target::Watch {
                        self.doc.watch_shots.get(self.watch_idx)
                    } else {
                        self.doc.shots.get(self.idx).map(|s| &s.src)
                    }
                }
                Import::TargetOverride(t) => {
                    self.doc.shots.get(self.idx).and_then(|s| s.override_ref(t))
                }
                _ => None,
            };
            let rem = BUDGET.saturating_sub(old)
                + if clear_demo {
                    0
                } else {
                    replacing.map_or(0, Source::pixels)
                };
            let src = match Source::load(&path, rem) {
                Ok(s) => s,
                Err(e) => {
                    errors.push(format!(
                        "{} — {e}",
                        path.file_name().unwrap_or_default().to_string_lossy()
                    ));
                    continue;
                }
            };

            let into_watch = matches!(kind, Import::WatchShots)
                || (matches!(kind, Import::Auto)
                    && self.view == View::Shot
                    && self.target == Target::Watch);
            let as_icon = matches!(kind, Import::Icon)
                || (matches!(kind, Import::Auto)
                    && !into_watch
                    && src.square()
                    && (was_demo || self.doc.icon.is_none()));

            if clear_demo {
                let app = self.doc.style.app.clone();
                let slogan = self.doc.style.slogan.clone();
                self.doc.clear_sample();
                self.idx = 0;
                self.watch_idx = 0;
                self.path = None;
                if app != "Sonora" {
                    self.doc.style.app = app
                }
                if slogan != "Muzyka w Twoim rytmie" {
                    self.doc.style.slogan = slogan
                }
            }

            if let Import::TargetOverride(t) = kind {
                if let Some(shot) = self.doc.shots.get_mut(self.idx) {
                    shot.set_override(t, Some(src));
                    self.doc.style.demo = false;
                    override_set = Some(t);
                }
            } else if as_icon {
                self.doc.icon = Some(src);
                icon_added = true;
            } else if matches!(kind, Import::Replace) {
                if self.view == View::Shot && self.target == Target::Watch {
                    if self.watch_idx < self.doc.watch_shots.len() {
                        self.doc.watch_shots[self.watch_idx] = src;
                        watch_added += 1;
                    }
                } else if self.idx < self.doc.shots.len() {
                    self.doc.shots[self.idx].src = src;
                    added += 1;
                }
            } else if into_watch {
                if self.doc.watch_shots.len() < MAX {
                    if watch_added == 0 {
                        self.watch_idx = self.doc.watch_shots.len();
                    }
                    self.doc.watch_shots.push(src);
                    self.doc.style.targets.watch = true;
                    watch_added += 1;
                } else {
                    errors.push(format!("{} — limit 8 zrzutów Wear OS", src.name));
                }
            } else if self.doc.shots.len() < MAX {
                if self.doc.shots.is_empty()
                    && !self.doc.style.phone_landscape
                    && src.img.width() > src.img.height()
                {
                    self.doc.style.phone_landscape = true;
                }
                if added == 0 {
                    self.idx = self.doc.shots.len();
                }
                self.doc.shots.push(Shot::new(src, Default::default()));
                added += 1;
            } else {
                errors.push(format!("{} — limit 8 zrzutów", src.name));
            }
        }

        if let Some(t) = override_set {
            self.dirty = true;
            self.view = View::Shot;
            self.target = t;
            self.notice(format!("Ustawiono własny zrzut dla: {}", t.label()));
        } else if watch_added > 0 {
            self.dirty = true;
            self.view = View::Shot;
            self.target = Target::Watch;
            self.notice(format!("Dodane zrzuty Wear OS: {watch_added}"));
        } else if added > 0 || icon_added {
            self.dirty = true;
            self.view = if added > 0 { View::Shot } else { View::Icon };
            if added > 0 && self.target == Target::Watch {
                self.target = Target::Phone;
            }
            self.notice(if added > 0 {
                format!("Dodane zrzuty ekranu: {added}")
            } else {
                "Wczytano ikonę".into()
            });
        }
        if !errors.is_empty() {
            let count = errors.len();
            errors.truncate(5);
            self.popup = Some(Popup::Error(format!(
                "Pominięte pliki ({count})\n{}",
                errors.join("\n")
            )));
        }
    }
    pub fn pick(&mut self, kind: Import) {
        let pick_kind = match kind {
            Import::Shots | Import::WatchShots => Pick::Images,
            _ => Pick::One,
        };
        match dialog::pick(pick_kind) {
            Ok(v) => self.import(v, kind),
            Err(e) => self.popup = Some(Popup::Error(e)),
        }
    }
    pub fn switch(&mut self, n: i32) {
        if self.view != View::Shot {
            return;
        }
        if self.target == Target::Watch {
            let k = self.doc.watch_shots.len() as i32;
            if k > 0 {
                self.watch_idx = (self.watch_idx as i32 + n).rem_euclid(k) as usize;
            }
        } else {
            let k = self.doc.shots.len() as i32;
            if k > 0 {
                self.idx = (self.idx as i32 + n).rem_euclid(k) as usize;
            }
        }
    }
    fn files(&self, one: bool) -> Vec<Item> {
        if !one {
            return export::items(&self.doc);
        }
        match self.view {
            View::Icon => self
                .doc
                .icon
                .is_some()
                .then_some(Item {
                    view: View::Icon,
                    target: None,
                    index: 0,
                })
                .into_iter()
                .collect(),
            View::Banner => {
                let has = !self.doc.style.app.trim().is_empty()
                    || !self.doc.style.slogan.trim().is_empty()
                    || (self.doc.style.banner_image && !self.doc.shots.is_empty());
                has.then_some(Item {
                    view: View::Banner,
                    target: None,
                    index: 0,
                })
                .into_iter()
                .collect()
            }
            View::Shot => {
                let (len, index) = if self.target == Target::Watch {
                    (self.doc.watch_shots.len(), self.watch_idx)
                } else {
                    (self.doc.shots.len(), self.idx)
                };
                (index < len)
                    .then_some(Item {
                        view: View::Shot,
                        target: Some(self.target),
                        index,
                    })
                    .into_iter()
                    .collect()
            }
        }
    }
    pub fn captions(&mut self) {
        if !self.doc.shots.is_empty() && !(self.view == View::Shot && self.target == Target::Watch)
        {
            self.popup = Some(Popup::Captions(
                self.doc.shots.iter().map(|s| s.text.clone()).collect(),
            ))
        }
    }
    fn modal(&mut self, ctx: &Context) {
        let Some(mut popup) = self.popup.take() else {
            return;
        };
        let wide = matches!(popup, Popup::Captions(_));
        let export_wide = matches!(popup, Popup::Export(_));
        let modal_w = if wide {
            700.
        } else if export_wide {
            468.
        } else {
            424.
        };
        let mut keep = true;
        let mut proceed = false;
        let mut only = false;
        let mut save_first = false;
        let modal = Modal::new(Id::new("popup"))
            .frame(
                Frame::new()
                    .fill(PANEL)
                    .inner_margin(24)
                    .corner_radius(18)
                    .stroke(Stroke::new(1.0_f32, LINE)),
            )
            .backdrop_color(Color32::from_black_alpha(190))
            .show(ctx, |ui| {
                ui.set_width(modal_w);
                let title = |ui: &mut Ui, t: &str| {
                    ui.label(RichText::new(t).font(font(21., true)).color(FG));
                    ui.add_space(8.);
                };
                let actions = |ui: &mut Ui, no: &str, yes: &str| -> (bool, bool) {
                    ui.add_space(14.);
                    let r = ui.allocate_space(vec2(modal_w, 40.)).1;
                    let lw = (modal_w * 0.39).round();
                    let a = button(ui, rc(r.left(), r.top(), lw, 40.), "no", no, "", false);
                    let b = button(
                        ui,
                        rc(r.left() + lw + 12., r.top(), modal_w - lw - 12., 40.),
                        "yes",
                        yes,
                        "",
                        true,
                    );
                    (a.clicked(), b.clicked())
                };
                match &mut popup {
                    Popup::Captions(lines) => {
                        title(ui, "Podpisy całej serii");
                        ui.label("Wpisz tekst w polach lub wklej listę klawiszami Ctrl+V. Jeden wiersz odpowiada jednemu zrzutowi. Nagłówek i podpis rozdziel tabulatorem lub znakiem |.");
                        ui.add_space(8.);
                        let r = ui.allocate_space(vec2(700., 20.)).1;
                        tx(ui.painter(), r.left() + 46., r.center().y, "Nagłówek", 13., true, TEXT);
                        tx(ui.painter(), r.left() + 332., r.center().y, "Podpis", 13., true, TEXT);
                        ScrollArea::vertical()
                            .id_salt("all-lines")
                            .max_height((ctx.screen_rect().height() - 270.).max(125.))
                            .show(ui, |ui| {
                                for (i, line) in lines.iter_mut().enumerate() {
                                    let r = ui.allocate_space(vec2(695., 40.)).1;
                                    tx(ui.painter(), r.left(), r.center().y, &format!("{:02}", i + 1), 13., true, ACC);
                                    edit(ui, rc(r.left() + 46., r.top(), 274., 40.), ("all-head", i), &mut line.title, "Nagłówek", 80);
                                    edit(ui, rc(r.left() + 332., r.top(), 359., 40.), ("all-sub", i), &mut line.sub, "Opcjonalnie", 140);
                                }
                            });
                        ui.add_space(10.);
                        let r = ui.allocate_space(vec2(700., 40.)).1;
                        if button(ui, rc(r.left() + 340., r.top(), 140., 40.), "cancel-all", "Anuluj", "", false).clicked() {
                            keep = false;
                        }
                        if button(ui, rc(r.left() + 492., r.top(), 208., 40.), "apply-all", "Zastosuj podpisy", "check", true).clicked() {
                            proceed = true;
                        }
                    }
                    Popup::Confirm(_) => {
                        title(ui, "Zapisać zmiany?");
                        ui.label("Niezapisane zmiany w projekcie zostaną utracone.");
                        ui.add_space(12.);
                        let r = ui.allocate_space(vec2(424., 40.)).1;
                        let (x, y) = (r.left(), r.top());
                        if button(ui, rc(x, y, 100., 40.), "abort", "Anuluj", "", false).clicked() {
                            keep = false;
                        }
                        if button(ui, rc(x + 110., y, 148., 40.), "forget", "Nie zapisuj", "", false).clicked() {
                            proceed = true;
                        }
                        if button(ui, rc(x + 268., y, 156., 40.), "save-now", "Zapisz", "save", true).clicked() {
                            save_first = true;
                            proceed = true;
                        }
                    }
                    Popup::Recovery(path) => {
                        title(ui, "Znaleziono kopię awaryjną");
                        ui.label("Wykryto zapisaną sesję z poprzedniego uruchomienia.");
                        if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                            ui.add_space(4.);
                            ui.label(RichText::new(name).color(ACC));
                        }
                        let (a, b) = actions(ui, "Ignoruj", "Otwórz kopię");
                        keep = !a;
                        proceed = b;
                    }
                    Popup::Error(message) => {
                        title(ui, "Sprawdź dane");
                        ScrollArea::vertical().max_height(280.).show(ui, |ui| {
                            ui.label(message.as_str());
                        });
                        ui.add_space(12.);
                        let r = ui.allocate_space(vec2(424., 38.)).1;
                        if button(ui, r, "ok", "Rozumiem", "", true).clicked() {
                            keep = false;
                        }
                    }
                    Popup::Done(dir) => {
                        title(ui, "Gotowe do dodania w Google Play");
                        ui.label("Pliki PNG zapisano w folderze");
                        ui.label(RichText::new(dir.display().to_string()).color(ACC));
                        ui.add_space(6.);
                        ui.label("Grafiki są posegregowane na podfoldery według urządzeń (telefon, tablet, laptop, wear-os).");
                        let (a, b) = actions(ui, "Zamknij", "Otwórz folder");
                        keep = !a;
                        proceed = b;
                    }
                    Popup::Waiting(_) => {
                        title(ui, "Eksportowanie grafik");
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label("Renderuję pliki PNG w pełnej rozdzielczości…");
                        });
                    }
                    Popup::Update(info) => {
                        let busy = self
                            .install_state
                            .as_ref()
                            .is_some_and(|s| s.is_busy());
                        title(
                            ui,
                            if busy {
                                "Aktualizowanie Kadr"
                            } else if info.available {
                                "Dostępna aktualizacja Kadr"
                            } else {
                                "Sprawdzanie aktualizacji"
                            },
                        );
                        ui.label(format!(
                            "Obecna wersja: v{}   →   Najnowsza na GitHub: {}",
                            info.current, info.latest
                        ));
                        ui.add_space(6.);
                        if let Some(st) = self.install_state.clone() {
                            match st {
                                crate::updater::InstallProgress::Downloading { done, total } => {
                                    let frac = if total > 0 {
                                        (done as f32 / total as f32).clamp(0.0, 1.0)
                                    } else {
                                        0.0
                                    };
                                    let label = if total > 0 {
                                        format!(
                                            "Pobieranie aktualizacji… {:.1} / {:.1} MB",
                                            done as f64 / 1_048_576.0,
                                            total as f64 / 1_048_576.0
                                        )
                                    } else {
                                        format!(
                                            "Pobieranie aktualizacji… {:.1} MB",
                                            done as f64 / 1_048_576.0
                                        )
                                    };
                                    ui.horizontal(|ui| {
                                        ui.spinner();
                                        ui.label(label);
                                    });
                                    ui.add_space(6.);
                                    ui.add(
                                        ProgressBar::new(frac)
                                            .desired_width(modal_w)
                                            .fill(ACC),
                                    );
                                    ui.add_space(4.);
                                    ui.label(
                                        RichText::new("Po pobraniu aplikacja sama się zaktualizuje i uruchomi ponownie.")
                                            .size(12.)
                                            .color(MUTE),
                                    );
                                }
                                crate::updater::InstallProgress::Verifying => {
                                    ui.horizontal(|ui| {
                                        ui.spinner();
                                        ui.label("Weryfikacja sumy kontrolnej SHA-256…");
                                    });
                                    ui.add_space(6.);
                                    ui.add(ProgressBar::new(0.86).desired_width(modal_w).fill(ACC));
                                }
                                crate::updater::InstallProgress::Extracting => {
                                    ui.horizontal(|ui| {
                                        ui.spinner();
                                        ui.label("Rozpakowywanie nowej wersji…");
                                    });
                                    ui.add_space(6.);
                                    ui.add(ProgressBar::new(0.93).desired_width(modal_w).fill(ACC));
                                }
                                crate::updater::InstallProgress::Installing => {
                                    ui.horizontal(|ui| {
                                        ui.spinner();
                                        ui.label("Podmienianie pliku i restart…");
                                    });
                                    ui.add_space(6.);
                                    ui.add(ProgressBar::new(0.99).desired_width(modal_w).fill(ACC));
                                }
                                crate::updater::InstallProgress::Done(_) => {
                                    ui.label(
                                        RichText::new("Zainstalowano! Uruchamianie nowej wersji…")
                                            .color(ACC),
                                    );
                                }
                                crate::updater::InstallProgress::Error(err) => {
                                    ui.label(RichText::new(err).color(col(0xffb193)));
                                    let (a, b) = actions(ui, "Zamknij", "Spróbuj ponownie");
                                    keep = !a;
                                    proceed = b;
                                    if keep && !proceed && ui.button("Otwórz na GitHub (ręcznie)").clicked() {
                                        crate::updater::open_release_page(&info.html_url);
                                    }
                                }
                            }
                        } else {
                            if info.available {
                                if info.asset_url.is_some() {
                                    let mb = info.asset_size as f64 / 1_048_576.0;
                                    let sz = if info.asset_size > 0 {
                                        format!(" ({mb:.1} MB)")
                                    } else {
                                        String::new()
                                    };
                                    ui.label(
                                        RichText::new(format!(
                                            "Kliknij „Aktualizuj teraz”, aby automatycznie pobrać{sz}, zweryfikować SHA-256 i zrestartować aplikację."
                                        ))
                                        .color(ACC),
                                    );
                                } else {
                                    ui.label(
                                        RichText::new("To wydanie nie ma paczki Portable do auto-aktualizacji.")
                                            .color(col(0xffcc84)),
                                    );
                                }
                                if self.dirty {
                                    ui.add_space(4.);
                                    ui.label(
                                        RichText::new("Uwaga: masz niezapisane zmiany — zapisz projekt przed restartem.")
                                            .size(12.5)
                                            .color(col(0xffcc84)),
                                    );
                                }
                            } else {
                                ui.label("Masz już najnowszą dostępną wersję programu.");
                            }
                            if !info.notes.is_empty() {
                                ui.add_space(6.);
                                ScrollArea::vertical().max_height(180.).show(ui, |ui| {
                                    ui.label(RichText::new(&info.notes).size(12.5).color(MUTE));
                                });
                            }
                            let yes_lbl = if info.available && info.asset_url.is_some() {
                                "Aktualizuj teraz"
                            } else if info.available {
                                "Otwórz Releases"
                            } else {
                                "Sprawdź ponownie"
                            };
                            let (a, b) = actions(ui, "Zamknij", yes_lbl);
                            keep = !a;
                            proceed = b;
                        }
                    }
                    Popup::Export(one) => {
                        title(ui, "Eksport do Google Play");
                        let r = ui.allocate_space(vec2(modal_w, 40.)).1;
                        only = segments(
                            ui,
                            r,
                            "export-kind",
                            &["Cały zestaw", "Tylko bieżąca grafika"],
                            *one as usize,
                        ) == 1;
                        if !only {
                            ui.add_space(6.);
                            let row = ui.allocate_space(vec2(modal_w, 34.)).1;
                            let cw = (modal_w - 24.) / 4.;
                            for (i, t) in Target::ALL.iter().enumerate() {
                                let b = rc(row.left() + i as f32 * (cw + 8.), row.top(), cw, 34.);
                                let on = self.doc.style.targets.get(*t);
                                let a = hit(ui, b, ("exp-target", i));
                                let bg = if on {
                                    ACTIVE
                                } else if a.hovered() {
                                    HOVER
                                } else {
                                    INPUT
                                };
                                card(ui.painter(), b, 11, bg, if on { ACC } else { LINE });
                                if on {
                                    ui.painter().circle_filled(b.left_center() + vec2(12., 0.), 3.5, ACC);
                                }
                                center(
                                    ui.painter(),
                                    b.center() + vec2(if on { 5. } else { 0. }, 0.),
                                    t.label(),
                                    12.,
                                    on,
                                    if on { FG } else { MUTE },
                                );
                                if a.clicked() {
                                    self.doc.style.targets.toggle(*t);
                                    self.dirty = true;
                                }
                            }
                        }
                        let files = self.files(only);
                        ui.add_space(6.);
                        ui.label(
                            RichText::new(format!("Pliki do zapisu: {}", files.len()))
                                .size(12.5)
                                .color(MUTE),
                        );
                        ScrollArea::vertical()
                            .max_height((ctx.screen_rect().height() - 400.).max(95.))
                            .id_salt("exports")
                            .show(ui, |ui| {
                                for item in &files {
                                    let r = ui.allocate_space(vec2(modal_w - 10., 20.)).1;
                                    let p = ui.painter();
                                    glyph(
                                        p,
                                        r.left_center() + vec2(9., 0.),
                                        if item.view == View::Icon {
                                            "icon"
                                        } else if item.view == View::Shot {
                                            "screen"
                                        } else {
                                            "image"
                                        },
                                        ACC,
                                    );
                                    tx(
                                        p,
                                        r.left() + 28.,
                                        r.center().y,
                                        &item.display(&self.doc),
                                        12.5,
                                        false,
                                        TEXT,
                                    );
                                    end(
                                        p,
                                        r.right(),
                                        r.center().y,
                                        if item.view == View::Icon { "RGBA" } else { "RGB" },
                                        11.5,
                                        true,
                                        MUTE,
                                    );
                                }
                            });
                        ui.add_space(4.);
                        if self.doc.style.demo {
                            ui.label(
                                RichText::new("Projekt demonstracyjny. Użyj własnych zrzutów i ikony przed publikacją.")
                                    .color(col(0xffcc84)),
                            );
                        }
                        if !only && self.doc.style.targets.watch && self.doc.watch_shots.is_empty() {
                            ui.label(
                                RichText::new("Wear OS jest włączony, ale brak zrzutów zegarka — podfolder wear-os zostanie pominięty.")
                                    .color(col(0xffcc84)),
                            );
                        }
                        if !only && self.doc.shots.len() < 2 && (self.doc.style.targets.phone || self.doc.style.targets.tablet || self.doc.style.targets.laptop) {
                            ui.label("Do publikacji w Google Play potrzebujesz co najmniej 2 zrzutów ekranu.");
                        }
                        if !only && self.doc.icon.is_none() {
                            ui.label("Brakuje ikony. Zestaw zostanie zapisany bez niej.");
                        }
                        if let Err(msg) = export::validate(&self.doc, &files) {
                            ui.label(RichText::new(msg).color(col(0xffb193)));
                            let r = ui.allocate_space(vec2(modal_w, 40.)).1;
                            if button(ui, r, "back", "Wróć do projektu", "", true).clicked() {
                                keep = false;
                            }
                        } else {
                            ui.label("W wybranej lokalizacji powstanie nowy folder z podkatalogami.");
                            let (a, b) = actions(ui, "Anuluj", "Wybierz folder");
                            keep = !a;
                            proceed = b;
                        }
                    }
                }
            });
        let install_busy = self.install_state.as_ref().is_some_and(|s| s.is_busy());
        if modal.should_close() && !matches!(popup, Popup::Waiting(_)) && !install_busy {
            self.install_state = None;
            return;
        }
        if !keep {
            if !install_busy {
                self.install_state = None;
            }
            return;
        }
        let result = (|| -> Res<()> {
            match popup {
                Popup::Captions(lines) if proceed => {
                    for (shot, line) in self.doc.shots.iter_mut().zip(lines) {
                        self.dirty |= shot.text != line;
                        shot.text = line;
                    }
                }
                Popup::Confirm(act) if proceed => {
                    if !save_first || self.save(false)? {
                        self.apply(ctx, act)?
                    }
                }
                Popup::Done(dir) if proceed => dialog::folder(&dir)?,
                Popup::Recovery(path) if proceed => {
                    self.apply(ctx, Action::Open(Some(path)))?;
                }
                Popup::Update(info) if proceed => {
                    if info.available && info.asset_url.is_some() {
                        self.start_update_install(ctx, info.clone());
                        self.popup = Some(Popup::Update(info));
                    } else if info.available {
                        crate::updater::open_release_page(&info.html_url);
                    } else {
                        self.install_state = None;
                        self.start_update_check(ctx, true);
                    }
                }
                Popup::Export(_) if proceed => {
                    if let Some(out) = dialog::pick(Pick::Folder)?.pop() {
                        let (send, recv) = mpsc::channel();
                        let p = self.doc.clone();
                        let items = self.files(only);
                        let c = ctx.clone();
                        std::thread::spawn(move || {
                            let _ = send.send(export::export(&p, &items, &out));
                            c.request_repaint();
                        });
                        self.popup = Some(Popup::Waiting(recv))
                    } else {
                        self.popup = Some(Popup::Export(only))
                    }
                }
                Popup::Export(_) => self.popup = Some(Popup::Export(only)),
                Popup::Waiting(recv) => match recv.try_recv() {
                    Ok(r) => {
                        self.popup = Some(Popup::Done(r?));
                        ctx.request_repaint()
                    }
                    Err(mpsc::TryRecvError::Disconnected) => {
                        return Err("Przerwano eksport.".into())
                    }
                    Err(_) => {
                        self.popup = Some(Popup::Waiting(recv));
                        ctx.request_repaint_after(Duration::from_millis(100));
                    }
                },
                p => self.popup = Some(p),
            }
            Ok(())
        })();
        if let Err(e) = result {
            self.popup = Some(Popup::Error(e))
        }
    }
    fn revision(&self) -> Revision {
        Revision {
            doc: self.doc.clone(),
            idx: self.idx,
            watch_idx: self.watch_idx,
            version: self.history.current,
        }
    }

    pub(crate) fn restore(&mut self, redo: bool) {
        let now = self.revision();
        let h = &mut self.history;
        let (from, to) = if redo {
            (&mut h.redo, &mut h.undo)
        } else {
            (&mut h.undo, &mut h.redo)
        };
        let Some(old) = from.pop() else { return };
        to.push(now);
        self.doc = old.doc;
        self.idx = old.idx;
        self.watch_idx = old.watch_idx;
        h.current = old.version;
        h.dragging = false;
        h.trim(&self.doc);
        self.dirty = h.saved != h.current;
        self.preview = None;
        self.hex_last = u32::MAX;
        self.icon_hex_last = u32::MAX;
        self.notice(if redo {
            "Ponowiono zmianę"
        } else {
            "Cofnięto zmianę"
        });
    }

    pub(crate) fn move_shot(&mut self, delta: isize) {
        if self.view != View::Shot {
            return;
        }
        let watch = self.target == Target::Watch;
        let (index, len) = if watch {
            (self.watch_idx, self.doc.watch_shots.len())
        } else {
            (self.idx, self.doc.shots.len())
        };
        let Some(next) = index.checked_add_signed(delta) else {
            return;
        };
        if index >= len || next >= len {
            return;
        }
        if watch {
            self.doc.swap_watch(index, next);
            self.watch_idx = next;
        } else {
            self.doc.swap(index, next);
            self.idx = next;
        }
        self.dirty = true;
    }

    pub fn frame(&mut self, ctx: &Context) {
        self.reset_history = false;
        let shortcuts = self.popup.is_none()
            && self.pick_rx.is_none()
            && !ctx.wants_keyboard_input()
            && !ctx.input(|i| i.pointer.any_down());
        if shortcuts && ctx.input(|i| i.modifiers.command && !i.modifiers.alt) {
            if ctx.input(|i| i.key_pressed(KeyCode::Z)) {
                self.restore(ctx.input(|i| i.modifiers.shift));
            } else if ctx.input(|i| i.key_pressed(KeyCode::Y)) {
                self.restore(true);
            }
        }
        let before = self.revision();
        if shortcuts && ctx.input(|i| i.modifiers.command && i.key_pressed(KeyCode::D)) {
            if let Err(e) = self.duplicate() {
                self.notice(e)
            }
        }
        if shortcuts
            && ctx.input(|i| {
                i.modifiers.command
                    && (i.key_released(KeyCode::V) || i.key_pressed(KeyCode::Insert))
            })
        {
            if let Err(e) = self.clipboard() {
                self.notice(e)
            }
        }
        if self.popup.is_none() {
            if let Err(e) = self.workflow(ctx) {
                self.popup = Some(Popup::Error(e));
            }
        }

        self.render_frame(ctx);
        let down = ctx.input(|i| i.pointer.any_down());
        if !self.reset_history && !same_content(&before.doc, &self.doc) {
            let h = &mut self.history;
            if !h.dragging {
                h.undo.push(before);
            }
            h.redo.clear();
            h.serial += 1;
            h.current = h.serial;
            h.dragging = down;
            h.trim(&self.doc);
            self.dirty = true;
        }
        self.autosave(self.history.current);
        if self.dirty {
            ctx.request_repaint_after(Duration::from_secs(2));
        }
        if !down {
            self.history.dragging = false;
        }
    }

    fn render_frame(&mut self, ctx: &Context) {
        #[cfg(not(test))]
        if !self.chrome_applied {
            self.chrome_applied = crate::win_chrome::apply_window_style();
        }
        if let Some((target, rx)) = self.pick_rx.take() {
            match rx.try_recv() {
                Ok(Some(rgb)) => {
                    match target {
                        PickTarget::Background => self.doc.style.color = Some(rgb),
                        PickTarget::IconBg => self.doc.style.icon_bg = Some(rgb),
                    }
                    self.dirty = true;
                    self.notice(format!(
                        "Pobrano kolor #{:02X}{:02X}{:02X}",
                        rgb[0], rgb[1], rgb[2]
                    ));
                    ctx.request_repaint();
                }
                Ok(None) => {}
                Err(mpsc::TryRecvError::Disconnected) => {}
                Err(mpsc::TryRecvError::Empty) => {
                    self.pick_rx = Some((target, rx));
                    ctx.request_repaint_after(Duration::from_millis(80));
                }
            }
        }
        if let Some((show_modal, rx)) = self.update_rx.take() {
            match rx.try_recv() {
                Ok(Ok(info)) => {
                    if info.available {
                        self.latest_update = Some(info.clone());
                        if !show_modal {
                            self.notice(format!("Dostępna nowa wersja Kadr: {}", info.latest));
                        }
                    } else if show_modal {
                        self.notice(format!("Masz najnowszą wersję (v{})", info.current));
                    }
                    if show_modal {
                        self.popup = Some(Popup::Update(info));
                    }
                    ctx.request_repaint();
                }
                Ok(Err(e)) => {
                    if show_modal {
                        self.popup = Some(Popup::Error(e));
                    }
                }
                Err(mpsc::TryRecvError::Disconnected) => {}
                Err(mpsc::TryRecvError::Empty) => {
                    self.update_rx = Some((show_modal, rx));
                    ctx.request_repaint_after(Duration::from_millis(120));
                }
            }
        }
        if let Some(Popup::Captions(lines)) = &mut self.popup {
            ctx.input_mut(|input| {
                input.events.retain(|e| {
                    if let Event::Paste(s) = e {
                        if s.trim_end_matches(['\r', '\n']).contains(['\n', '\t', '|']) {
                            for (line, row) in lines.iter_mut().zip(s.lines()) {
                                let (t, d) = row.split_once(['\t', '|']).unwrap_or((row, ""));
                                line.title = t.trim().chars().take(80).collect();
                                line.sub = d.trim().replace('\t', " ").chars().take(140).collect();
                            }
                            return false;
                        }
                    }
                    true
                })
            });
        }
        if let Some(rx) = self.install_rx.take() {
            let mut keep_rx = true;
            let mut relaunch_path = None;
            loop {
                match rx.try_recv() {
                    Ok(st) => {
                        if let crate::updater::InstallProgress::Done(ref p) = st {
                            relaunch_path = Some(p.clone());
                            keep_rx = false;
                        } else if matches!(st, crate::updater::InstallProgress::Error(_)) {
                            keep_rx = false;
                        }
                        self.install_state = Some(st);
                        ctx.request_repaint();
                    }
                    Err(mpsc::TryRecvError::Disconnected) => {
                        keep_rx = false;
                        break;
                    }
                    Err(mpsc::TryRecvError::Empty) => break,
                }
            }
            if keep_rx {
                self.install_rx = Some(rx);
                ctx.request_repaint_after(Duration::from_millis(100));
            }
            if let Some(new_exe) = relaunch_path {
                match crate::updater::relaunch(&new_exe) {
                    Ok(()) => {
                        self.allow_close = true;
                        ctx.send_viewport_cmd(ViewportCommand::Close);
                    }
                    Err(e) => {
                        self.install_state = Some(crate::updater::InstallProgress::Error(e));
                    }
                }
            }
        }
        if ctx.input(|i| i.viewport().close_requested()) && !self.allow_close {
            if matches!(self.popup, Some(Popup::Waiting(_)))
                || self.install_state.as_ref().is_some_and(|s| s.is_busy())
            {
                ctx.send_viewport_cmd(ViewportCommand::CancelClose)
            } else if self.dirty {
                ctx.send_viewport_cmd(ViewportCommand::CancelClose);
                self.popup = Some(Popup::Confirm(Action::Close))
            }
        }
        if self.popup.is_none() {
            let (paths, pos) = ctx.input(|i| {
                (
                    i.raw
                        .dropped_files
                        .iter()
                        .filter_map(|f| f.path.clone())
                        .collect::<Vec<_>>(),
                    i.pointer.hover_pos(),
                )
            });
            if paths.len() == 1
                && paths[0]
                    .extension()
                    .is_some_and(|s| s.eq_ignore_ascii_case("kadr"))
            {
                self.change(ctx, Action::Open(Some(paths[0].clone())))
            } else if paths.len() == 1
                && paths[0]
                    .extension()
                    .is_some_and(|s| s.eq_ignore_ascii_case("apk") || s.eq_ignore_ascii_case("aab"))
            {
                match crate::android::import(&paths[0], &mut self.doc) {
                    Ok(msg) => {
                        self.notice(msg);
                        self.idx = 0;
                        self.watch_idx = 0;
                    }
                    Err(e) => self.popup = Some(Popup::Error(e)),
                }
            } else if !paths.is_empty() {
                let kind = if paths.len() == 1 && pos.is_some_and(|p| self.icon_zone.contains(p)) {
                    Import::Icon
                } else {
                    Import::Auto
                };
                self.import(paths, kind)
            }
            if ctx.input(|i| i.key_pressed(KeyCode::Escape)) {
                self.full = false
            }
            if !ctx.wants_keyboard_input() {
                if ctx.input(|i| i.key_pressed(KeyCode::ArrowRight)) {
                    if ctx.input(|i| i.modifiers.alt) {
                        self.move_shot(1)
                    } else {
                        self.switch(1)
                    }
                }
                if ctx.input(|i| i.key_pressed(KeyCode::ArrowLeft)) {
                    if ctx.input(|i| i.modifiers.alt) {
                        self.move_shot(-1)
                    } else {
                        self.switch(-1)
                    }
                }
            }
            let key =
                |key| ctx.input(|i| i.modifiers.command && !i.modifiers.alt && i.key_pressed(key));
            if key(KeyCode::T) {
                self.captions()
            }
            if key(KeyCode::O) {
                self.change(ctx, Action::Open(None))
            }
            if key(KeyCode::N) {
                self.change(ctx, Action::New)
            }
            if key(KeyCode::S) {
                if let Err(e) = self.save(ctx.input(|i| i.modifiers.shift)) {
                    self.popup = Some(Popup::Error(e))
                }
            }
            if key(KeyCode::E) {
                self.popup = Some(Popup::Export(false))
            }
        }
        CentralPanel::default()
            .frame(Frame::new().fill(BG))
            .show(ctx, |ui| {
                self.editor(ui);
                if self.popup.is_none() && !self.full {
                    Self::resize_handles(ui);
                }
            });
        if self.popup.is_none() {
            if let Some((t, msg)) = &self.note {
                let age = t.elapsed();
                if age < Duration::from_secs(3) {
                    let p = ctx.layer_painter(LayerId::new(Order::Foreground, Id::new("toast")));
                    let w = p.layout_no_wrap(msg.clone(), font(13., true), FG).size().x + 42.;
                    let r = Rect::from_center_size(
                        ctx.screen_rect().center_bottom() - vec2(0., STATUS_H + 34.),
                        vec2(w, 42.),
                    );
                    card(&p, r, 12, ACTIVE, ACC);
                    center(&p, r.center(), msg, 13., true, ACC);
                    ctx.request_repaint_after(Duration::from_secs(3) - age)
                } else {
                    self.note = None
                }
            }
            if ctx.input(|i| !i.raw.hovered_files.is_empty()) {
                let p = ctx.layer_painter(LayerId::new(Order::Foreground, Id::new("drop")));
                let r = ctx.screen_rect();
                p.rect_filled(r, 0, Color32::from_black_alpha(204));
                p.rect_stroke(
                    r.shrink(16.),
                    16,
                    Stroke::new(2.0_f32, ACC),
                    StrokeKind::Inside,
                );
                center(
                    &p,
                    r.center(),
                    "Upuść obrazy lub projekt .kadr",
                    26.,
                    true,
                    FG,
                );
                let hint = if self.view == View::Shot && self.target == Target::Watch {
                    "Upuszczone pliki trafią do listy zrzutów Wear OS."
                } else {
                    "Pierwszy kwadratowy obraz trafi do pustego pola ikony aplikacji."
                };
                center(&p, r.center() + vec2(0., 44.), hint, 15., false, TEXT);
            }
        }
        self.modal(ctx);
        self.draw_splash_curtain(ctx);
        self.thumb
            .retain(|key, _| self.doc.all_sources().any(|s| s.id == *key));
    }
    fn resize_handles(ui: &mut Ui) {
        let maximized = ui.ctx().input(|i| i.viewport().maximized.unwrap_or(false));
        if maximized {
            return;
        }
        let r = ui.ctx().screen_rect();
        let e = 5.0;
        let c = 12.0;
        let zones = [
            (
                "rs-nw",
                rc(r.left(), r.top(), c, c),
                ResizeDirection::NorthWest,
                CursorIcon::ResizeNwSe,
            ),
            (
                "rs-ne",
                rc(r.right() - c, r.top(), c, c),
                ResizeDirection::NorthEast,
                CursorIcon::ResizeNeSw,
            ),
            (
                "rs-sw",
                rc(r.left(), r.bottom() - c, c, c),
                ResizeDirection::SouthWest,
                CursorIcon::ResizeNeSw,
            ),
            (
                "rs-se",
                rc(r.right() - c, r.bottom() - c, c, c),
                ResizeDirection::SouthEast,
                CursorIcon::ResizeNwSe,
            ),
            (
                "rs-n",
                rc(r.left() + c, r.top(), (r.width() - 2.0 * c).max(0.0), e),
                ResizeDirection::North,
                CursorIcon::ResizeVertical,
            ),
            (
                "rs-s",
                rc(
                    r.left() + c,
                    r.bottom() - e,
                    (r.width() - 2.0 * c).max(0.0),
                    e,
                ),
                ResizeDirection::South,
                CursorIcon::ResizeVertical,
            ),
            (
                "rs-w",
                rc(r.left(), r.top() + c, e, (r.height() - 2.0 * c).max(0.0)),
                ResizeDirection::West,
                CursorIcon::ResizeHorizontal,
            ),
            (
                "rs-e",
                rc(
                    r.right() - e,
                    r.top() + c,
                    e,
                    (r.height() - 2.0 * c).max(0.0),
                ),
                ResizeDirection::East,
                CursorIcon::ResizeHorizontal,
            ),
        ];
        for (id, zr, dir, cur) in zones {
            let resp = ui
                .interact(zr, Id::new(id), Sense::drag())
                .on_hover_cursor(cur);
            if resp.drag_started_by(PointerButton::Primary) {
                ui.ctx()
                    .send_viewport_cmd(ViewportCommand::BeginResize(dir));
            }
        }
    }
    fn draw_splash_curtain(&mut self, ctx: &Context) {
        let Some(start) = self.splash_start else {
            return;
        };
        const SETTLE_S: f32 = 0.16;
        const SLIDE_S: f32 = 0.95;
        let elapsed = start.elapsed().as_secs_f32();
        if elapsed >= SETTLE_S + SLIDE_S {
            self.splash_start = None;
            return;
        }
        let u = ((elapsed - SETTLE_S) / SLIDE_S).clamp(0.0, 1.0);
        // easeInOutCubic matching TurboTorrent's SplashCurtain
        let eased = if u < 0.5 {
            4.0 * u * u * u
        } else {
            1.0 - (-2.0 * u + 2.0).powi(3) / 2.0
        };
        let r = ctx.screen_rect();
        let (w, h) = (r.width(), r.height());
        let diameter = (w * w + h * h).sqrt() + 8.0;
        let radius = diameter * 0.5;
        let travel = (diameter + w) * 0.5 + 4.0;
        let p = ctx.layer_painter(LayerId::new(Order::Foreground, Id::new("splash-curtain")));
        let p = p.with_clip_rect(r);
        let cy = r.center().y;
        let cx = r.center().x;
        p.circle_filled(pos2(cx - travel * eased, cy), radius, CURTAIN);
        p.circle_filled(pos2(cx + travel * eased, cy), radius, CURTAIN);
        ctx.request_repaint();
    }
}

use eframe::egui::Key as KeyCode;

#[derive(Clone, Copy)]
pub enum Import {
    Shots,
    Icon,
    Replace,
    TargetOverride(Target),
    WatchShots,
    Auto,
}

impl eframe::App for Studio {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.frame(ctx);
        if self.live_ui {
            let (inner, outer, maxd) = ctx.input(|i| {
                let vp = i.viewport();
                (vp.inner_rect, vp.outer_rect, vp.maximized.unwrap_or(false))
            });
            if !maxd {
                if let Some(r) = inner {
                    if r.width() >= 960.0 && r.height() >= 568.0 {
                        self.last_ui = Some(crate::workflow::UiState {
                            width: r.width(),
                            height: r.height(),
                            x: outer.map(|o| o.left()),
                            y: outer.map(|o| o.top()),
                        });
                    }
                }
            }
        }
    }
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if self.live_ui {
            if let Some(ref st) = self.last_ui {
                crate::workflow::save_ui_state(st);
            }
        }
    }
}
