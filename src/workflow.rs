use crate::{
    app::{Popup, Studio},
    dialog::{self, Pick},
    i18n,
    project::*,
};
use eframe::egui;
use std::{
    path::PathBuf,
    sync::mpsc,
    time::{Duration, Instant},
};
pub struct Tools {
    pub open: bool,
    lang: String,
    last: Instant,
    version: Option<u64>,
    backup: PathBuf,
    pending: Option<mpsc::Receiver<Res<Vec<u8>>>>,
    saving: Option<mpsc::Receiver<Res<()>>>,
}
pub fn app_data_dir() -> PathBuf {
    #[cfg(windows)]
    {
        if let Some(base) = std::env::var_os("LOCALAPPDATA") {
            return PathBuf::from(base).join("Kadr");
        }
    }
    #[cfg(not(windows))]
    {
        if let Some(base) = std::env::var_os("XDG_DATA_HOME") {
            return PathBuf::from(base).join("kadr");
        }
        if let Some(home) = std::env::var_os("HOME") {
            return PathBuf::from(home).join(".local/share/kadr");
        }
    }
    std::env::temp_dir().join("Kadr")
}
pub fn recovery() -> PathBuf {
    app_data_dir().join("Recovery")
}
pub fn latest_recovery() -> Option<PathBuf> {
    let entries = std::fs::read_dir(recovery()).ok()?;
    entries
        .flatten()
        .filter_map(|e| {
            let p = e.path();
            if !p.extension().is_some_and(|x| x.eq_ignore_ascii_case("kadr")) {
                return None;
            }
            let meta = e.metadata().ok()?;
            if meta.len() == 0 {
                return None;
            }
            Some((meta.modified().ok()?, p))
        })
        .max_by_key(|(t, _)| *t)
        .map(|(_, p)| p)
}
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct UiState {
    pub width: f32,
    pub height: f32,
    pub x: Option<f32>,
    pub y: Option<f32>,
}
fn ui_state_path() -> PathBuf {
    app_data_dir().join("ui_state.json")
}
pub fn load_ui_state() -> Option<UiState> {
    let raw = std::fs::read(ui_state_path()).ok()?;
    let st: UiState = serde_json::from_slice(&raw).ok()?;
    if st.width < 960.0 || st.height < 568.0 || st.width > 10000.0 || st.height > 10000.0 {
        return None;
    }
    Some(st)
}
pub fn save_ui_state(st: &UiState) {
    if st.width < 960.0 || st.height < 568.0 {
        return;
    }
    let dir = app_data_dir();
    if std::fs::create_dir_all(&dir).is_ok() {
        if let Ok(json) = serde_json::to_vec(st) {
            let _ = std::fs::write(ui_state_path(), json);
        }
    }
}
impl Default for Tools {
    fn default() -> Self {
        Self {
            open: false,
            lang: "pl-PL".into(),
            last: Instant::now(),
            version: None,
            backup: recovery().join(format!(
                "sesja-{}-{}.kadr",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_millis()
            )),
            pending: None,
            saving: None,
        }
    }
}
impl Studio {
    pub fn autosave(&mut self, version: u64) {
        if let Some(rx) = &self.tools.saving {
            match rx.try_recv() {
                Ok(Ok(())) => self.tools.saving = None,
                Err(mpsc::TryRecvError::Empty) => return,
                _ => {
                    self.tools.saving = None;
                    self.tools.version = None;
                    self.notice("Nie udało się zapisać kopii awaryjnej")
                }
            }
        }
        if self.dirty
            && self.tools.version != Some(version)
            && self.tools.last.elapsed() >= Duration::from_secs(60)
        {
            self.tools.last = Instant::now();
            self.tools.version = Some(version);
            let path = self.tools.backup.clone();
            let doc = self.doc.clone();
            let (tx, rx) = mpsc::channel();
            self.tools.saving = Some(rx);
            std::thread::spawn(move || {
                let result = std::fs::create_dir_all(recovery())
                    .map_err(err)
                    .and_then(|_| doc.save(&path));
                let _ = tx.send(result);
            });
        }
    }
    pub fn duplicate(&mut self) -> Res<()> {
        if self.view != View::Shot {
            return Err("Wybierz zrzut".into());
        }
        let mut p = self.doc.clone();
        if self.target == Target::Watch {
            if p.watch_shots.len() >= MAX {
                return Err("Limit 8 zrzutów".into());
            }
            let mut src = p
                .watch_shots
                .get(self.watch_idx)
                .ok_or("Brak zrzutu")?
                .clone();
            src.new_id();
            p.watch_shots.insert(self.watch_idx + 1, src);
        } else {
            if p.shots.len() >= MAX {
                return Err("Limit 8 zrzutów".into());
            }
            let mut src = p.shots.get(self.idx).ok_or("Brak zrzutu")?.clone();
            src.src.new_id();
            p.shots.insert(self.idx + 1, src);
            if p.style.banner_index > self.idx {
                p.style.banner_index += 1
            }
        }
        if p.used() > BUDGET {
            return Err("Limit 240 Mpx".into());
        }
        self.doc = p;
        if self.target == Target::Watch {
            self.watch_idx += 1
        } else {
            self.idx += 1
        }
        Ok(())
    }
    pub fn insert_png(&mut self, bytes: Vec<u8>, name: &str) -> Res<()> {
        let src = Source::new(name.into(), bytes, BUDGET)?;
        let mut p = self.doc.clone();
        if p.style.demo {
            self.idx = 0;
            self.watch_idx = 0;
            self.path = None;
        }
        p.clear_sample();
        if self.view == View::Icon {
            p.style.color = Some(crate::render::accent(&src.img));
            p.icon = Some(src)
        } else if self.target == Target::Watch {
            if !src.square() {
                return Err("Wear OS wymaga kwadratowego zrzutu".into());
            }
            if let Some(s) = p.watch_shots.get_mut(self.watch_idx) {
                *s = src
            } else {
                p.watch_shots.push(src);
                self.watch_idx = 0
            }
            p.style.targets.watch = true;
        } else if let Some(s) = p.shots.get_mut(self.idx) {
            if self.target == Target::Phone {
                s.src = src
            } else {
                s.set_override(self.target, Some(src))
            }
        } else {
            p.shots.push(Shot::new(src, CopyText::default()));
            self.idx = 0;
        }
        if p.used() > BUDGET {
            return Err("Limit 240 Mpx".into());
        }
        self.doc = p;
        Ok(())
    }
    pub fn clipboard(&mut self) -> Res<()> {
        let img = arboard::Clipboard::new()
            .map_err(err)?
            .get_image()
            .map_err(err)?;
        if img.width.saturating_mul(img.height) > 18_000_000 {
            return Err("Limit 18 Mpx".into());
        }
        let mut b = std::io::Cursor::new(Vec::new());
        image::write_buffer_with_format(
            &mut b,
            &img.bytes,
            img.width as u32,
            img.height as u32,
            image::ExtendedColorType::Rgba8,
            image::ImageFormat::Png,
        )
        .map_err(err)?;
        self.insert_png(b.into_inner(), "schowek.png")
    }
    pub fn workflow(&mut self, ctx: &egui::Context) -> Res<()> {
        if let Some(rx) = &self.tools.pending {
            if let Ok(result) = rx.try_recv() {
                self.tools.pending = None;
                self.insert_png(result?, "adb.png")?;
                self.notice("Wstawiono zrzut ADB");
            } else {
                egui::Modal::new("adb-wait".into()).show(ctx, |ui| {
                    ui.label("Pobieranie zrzutu z urządzenia…");
                });
                return Ok(());
            }
        }
        if !self.tools.open {
            return Ok(());
        }
        let mut open = true;
        let inner = egui::Window::new("Publikacja")
            .open(&mut open)
            .resizable(false)
            .show(ctx, |ui| -> Res<()> {
                if !self.doc.style.package.is_empty() {
                    ui.label(&self.doc.style.package);
                }
                if ui.button("Wklej obraz ze schowka").clicked() {
                    self.clipboard()?;
                }
                ui.label("Urządzenie Android  •  aktywny slajd");
                if ui.button("Pobierz z ADB w trybie demo").clicked() {
                    let (tx, rx) = mpsc::channel();
                    self.tools.pending = Some(rx);
                    let ctx = ctx.clone();
                    std::thread::spawn(move || {
                        let _ = tx.send(crate::adb::capture());
                        ctx.request_repaint();
                    });
                }
                ui.separator();
                ui.label("Język do wczytania z JSON");
                ui.text_edit_singleline(&mut self.tools.lang);
                if ui.button("Zapisz szablon tekstów w folderze").clicked() {
                    if let Some(dir) = dialog::pick(Pick::Folder)?.pop() {
                        i18n::template(&self.doc, &dir.join("teksty.json"))?;
                        self.notice("Zapisano teksty.json")
                    }
                }
                if ui.button("Wczytaj podpisy z JSON").clicked() {
                    if let Some(path) = dialog::pick(Pick::Json)?.pop() {
                        i18n::import(&mut self.doc, &path, &self.tools.lang)?;
                    }
                }
                if ui.button("JSON → ZIP wszystkich języków").clicked() {
                    if let Some(json) = dialog::pick(Pick::Json)?.pop() {
                        if let Some(dir) = dialog::pick(Pick::Folder)?.pop() {
                            let p = self.doc.clone();
                            let (tx, rx) = mpsc::channel();
                            let ctx = ctx.clone();
                            std::thread::spawn(move || {
                                let _ = tx.send(i18n::bundle(&p, &json, &dir).map(|_| dir));
                                ctx.request_repaint();
                            });
                            self.popup = Some(Popup::Waiting(rx));
                        }
                    }
                }
                ui.separator();
                if ui.button("Otwórz folder kopii awaryjnych").clicked() {
                    std::fs::create_dir_all(recovery()).map_err(err)?;
                    dialog::folder(&recovery())?;
                }
                ui.label("Ctrl+D   Duplikuj      Ctrl+V   Wklej obraz      G   Siatka");
                Ok(())
            });
        self.tools.open = open;
        if let Some(Err(e)) = inner.and_then(|r| r.inner) {
            return Err(e);
        }
        Ok(())
    }
}
