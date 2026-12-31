use crate::{project::*, render::render};
use std::{
    collections::HashSet,
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::atomic::{AtomicUsize, Ordering},
};
use tiny_skia::Pixmap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Item {
    pub view: View,
    pub target: Option<Target>,
    pub index: usize,
}

impl Item {
    pub fn rel_path(&self, p: &Project) -> PathBuf {
        match self.view {
            View::Icon => PathBuf::from("ikona-512x512.png"),
            View::Banner => PathBuf::from("baner-1024x500.png"),
            View::Shot => {
                let t = self.target.unwrap_or(Target::Phone);
                let (w, h) = t.size(&p.style);
                PathBuf::from(t.dir()).join(format!(
                    "{}-{:02}-{w}x{h}.png",
                    t.prefix(),
                    self.index + 1
                ))
            }
        }
    }
    pub fn display(&self, p: &Project) -> String {
        self.rel_path(p).to_string_lossy().replace('\\', "/")
    }
}

pub fn items(p: &Project) -> Vec<Item> {
    let mut files = vec![];
    if p.icon.is_some() {
        files.push(Item {
            view: View::Icon,
            target: None,
            index: 0,
        });
    }
    if !p.style.app.trim().is_empty()
        || !p.style.slogan.trim().is_empty()
        || p.style.banner_image && !p.shots.is_empty()
    {
        files.push(Item {
            view: View::Banner,
            target: None,
            index: 0,
        });
    }
    for t in Target::ALL {
        if !p.style.targets.get(t) {
            continue;
        }
        let count = if t == Target::Watch {
            p.watch_shots.len()
        } else {
            p.shots.len()
        };
        files.extend((0..count).map(|index| Item {
            view: View::Shot,
            target: Some(t),
            index,
        }));
    }
    files
}

pub fn validate(p: &Project, items: &[Item]) -> Res<()> {
    if p.shots.len() > MAX || p.watch_shots.len() > MAX {
        return Err("Limit 8 zrzutów na typ urządzenia".into());
    }
    if items.is_empty() {
        return Err("Dodaj zrzut, ikonę lub nazwę aplikacji (albo zaznacz cel eksportu).".into());
    }
    for i in items
        .iter()
        .filter(|i| i.view == View::Shot && i.target == Some(Target::Watch))
    {
        let src = p
            .watch_shots
            .get(i.index)
            .ok_or("Brakuje zrzutu Wear OS.")?;
        if !src.square() {
            return Err(format!(
                "Wear OS — zrzut {}. Google Play wymaga kwadratowego zrzutu bez przezroczystości. Podmień plik albo odznacz Wear OS.",
                i.index + 1
            ));
        }
    }
    Ok(())
}

pub fn encode(pm: &Pixmap, icon: bool) -> Res<Vec<u8>> {
    let mut data = Vec::new();
    if icon {
        data.reserve(pm.data().len());
        for px in pm.pixels() {
            let p = px.demultiply();
            data.extend_from_slice(&[p.red(), p.green(), p.blue(), p.alpha()]);
        }
    } else {
        data.reserve(pm.data().len() / 4 * 3);
        for px in pm.data().chunks_exact(4) {
            data.extend_from_slice(&px[..3])
        }
    }
    let mut out = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut out, pm.width(), pm.height());
        enc.set_color(if icon {
            png::ColorType::Rgba
        } else {
            png::ColorType::Rgb
        });
        enc.set_source_srgb(png::SrgbRenderingIntent::Perceptual);
        enc.set_depth(png::BitDepth::Eight);
        enc.set_compression(if icon {
            png::Compression::Best
        } else {
            png::Compression::Default
        });
        enc.set_adaptive_filter(png::AdaptiveFilterType::Adaptive);
        let mut writer = enc.write_header().map_err(err)?;
        writer.write_image_data(&data).map_err(err)?;
        writer.finish().map_err(err)?;
    }
    if icon && out.len() > 1024 * 1024 {
        return Err(
            "Ikona przekracza 1024 KB. Uprość obraz lub wybierz jednolite tło ikony.".into(),
        );
    }
    if out.len() > 8 * 1024 * 1024 {
        return Err("Grafika przekracza 8 MiB".into());
    }
    Ok(out)
}

pub fn export(p: &Project, items: &[Item], parent: &Path) -> Res<PathBuf> {
    validate(p, items)?;

    // Równoległy render i kodowanie PNG zanim utworzymy katalog docelowy.
    let next = AtomicUsize::new(0);
    let workers = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4)
        .min(items.len().max(1));

    let rendered: Vec<(PathBuf, Vec<u8>)> = std::thread::scope(|s| -> Res<_> {
        let handles: Vec<_> = (0..workers)
            .map(|_| {
                let next = &next;
                s.spawn(move || -> Res<Vec<(PathBuf, Vec<u8>)>> {
                    let mut local = Vec::new();
                    loop {
                        let k = next.fetch_add(1, Ordering::Relaxed);
                        let Some(item) = items.get(k) else { break };
                        let target = item.target.unwrap_or(Target::Phone);
                        let pm = render(p, item.view, target, item.index, 1., true)
                            .ok_or_else(|| format!("Brakuje grafiki: {}", item.display(p)))?;
                        let expected = match item.view {
                            View::Icon => (512, 512),
                            View::Banner => (1024, 500),
                            View::Shot => target.size(&p.style),
                        };
                        if (pm.width(), pm.height()) != expected {
                            return Err(format!("Nieprawidłowy rozmiar: {}", item.display(p)));
                        }
                        let bytes = encode(&pm, item.view == View::Icon)
                            .map_err(|e| format!("{} — {e}", item.display(p)))?;
                        local.push((item.rel_path(p), bytes));
                    }
                    Ok(local)
                })
            })
            .collect();
        let mut all = Vec::with_capacity(items.len());
        for h in handles {
            let chunk = h
                .join()
                .map_err(|_| "Błąd wątku podczas renderowania.".to_string())??;
            all.extend(chunk);
        }
        Ok(all)
    })?;

    let name = format!("Google Play - {}", safe_name(&p.style.app));
    let dest = (1..10000)
        .map(|k| {
            if k == 1 {
                parent.join(&name)
            } else {
                parent.join(format!("{name} ({k})"))
            }
        })
        .find_map(|dir| match fs::create_dir(&dir) {
            Ok(()) => Some(Ok(dir)),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => None,
            Err(e) => Some(Err(err(e))),
        })
        .ok_or("Brak wolnej nazwy folderu")??;

    let mut created_files = Vec::new();
    let mut created_dirs = HashSet::new();
    let result = (|| -> Res<()> {
        for (rel, bytes) in rendered {
            let path = dest.join(&rel);
            if let Some(sub) = path.parent().filter(|d| *d != dest) {
                if created_dirs.insert(sub.to_path_buf()) {
                    fs::create_dir_all(sub).map_err(err)?;
                }
            }
            let mut f = fs::File::create_new(&path).map_err(err)?;
            created_files.push(path);
            f.write_all(&bytes).map_err(err)?;
            f.sync_all().map_err(err)?;
        }
        Ok(())
    })();

    if let Err(e) = result {
        for file in created_files {
            let _ = fs::remove_file(file);
        }
        for dir in created_dirs {
            let _ = fs::remove_dir(dir);
        }
        let _ = fs::remove_dir(dest);
        return Err(e);
    }
    Ok(dest)
}
