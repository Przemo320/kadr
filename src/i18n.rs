use crate::{export, project::*};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    path::{Path, PathBuf},
};

#[derive(Serialize, Deserialize)]
pub struct Texts {
    app: String,
    slogan: String,
    shots: Vec<CopyText>,
}
type Catalog = BTreeMap<String, Texts>;
pub fn template(p: &Project, path: &Path) -> Res<()> {
    let value = Texts {
        app: p.style.app.clone(),
        slogan: p.style.slogan.clone(),
        shots: p.shots.iter().map(|s| s.text.clone()).collect(),
    };
    let data = serde_json::to_vec_pretty(&BTreeMap::from([("pl-PL", value)])).map_err(err)?;
    let mut f = fs::File::create_new(path).map_err(err)?;
    f.write_all(&data).map_err(err)
}
fn catalog(p: &Project, path: &Path) -> Res<Catalog> {
    if fs::metadata(path).map_err(err)?.len() > 4_194_304 {
        return Err("Za duży plik JSON".into());
    }
    let map: Catalog = serde_json::from_slice(&fs::read(path).map_err(err)?).map_err(err)?;
    if map.is_empty() || map.len() > 100 {
        return Err("Wymagane 1–100 języków".into());
    }
    for (lang, t) in &map {
        if lang.len() > 32
            || !lang
                .split('-')
                .all(|s| !s.is_empty() && s.bytes().all(|c| c.is_ascii_alphanumeric()))
            || t.shots.len() != p.shots.len()
        {
            return Err(format!("Sprawdź kod języka i liczbę slajdów dla {lang}"));
        }
        if t.app.chars().count() > 80
            || t.slogan.chars().count() > 140
            || t.shots
                .iter()
                .any(|a| a.title.chars().count() > 80 || a.sub.chars().count() > 140)
        {
            return Err(format!(
                "{lang}: limit 80 znaków nazwy lub tytułu, 140 znaków opisu"
            ));
        }
    }
    Ok(map)
}
fn apply(p: &mut Project, t: Texts) {
    p.style.app = t.app;
    p.style.slogan = t.slogan;
    for (s, text) in p.shots.iter_mut().zip(t.shots) {
        s.text = text
    }
}
pub fn import(p: &mut Project, path: &Path, lang: &str) -> Res<()> {
    let mut c = catalog(p, path)?;
    apply(
        p,
        c.remove(lang.trim())
            .ok_or("Brak wskazanego języka w JSON")?,
    );
    Ok(())
}
pub fn bundle(p: &Project, json: &Path, out: &Path) -> Res<PathBuf> {
    let c = catalog(p, json)?;
    fs::create_dir_all(out).map_err(err)?;
    let dest = out.join("fastlane.zip");
    let tmp = tempfile::NamedTempFile::new_in(out).map_err(err)?;
    let mut w = zip::ZipWriter::new(tmp);
    let opt =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for (lang, t) in c {
        let mut p = p.clone();
        apply(&mut p, t);
        let files = export::items(&p);
        let tmpdir = tempfile::tempdir().map_err(err)?;
        let dir = export::export(&p, &files, tmpdir.path())?;
        for item in files {
            let base = format!("fastlane/metadata/android/{lang}/images");
            let name = match item.view {
                View::Icon => format!("{base}/icon.png"),
                View::Banner => format!("{base}/featureGraphic.png"),
                View::Shot => {
                    let sub = match item.target.unwrap() {
                        Target::Phone => "phoneScreenshots",
                        Target::Tablet => "tenInchScreenshots",
                        Target::Watch => "wearScreenshots",
                        Target::Laptop => "",
                    };
                    if sub.is_empty() {
                        format!("chromebook/{lang}/{:02}.png", item.index + 1)
                    } else {
                        format!("{base}/{sub}/{:02}.png", item.index + 1)
                    }
                }
            };
            w.start_file(name, opt).map_err(err)?;
            std::io::copy(
                &mut fs::File::open(dir.join(item.rel_path(&p))).map_err(err)?,
                &mut w,
            )
            .map_err(err)?;
        }
    }
    let f = w.finish().map_err(err)?;
    f.as_file().sync_all().map_err(err)?;
    f.persist_noclobber(&dest).map_err(err)?;
    Ok(dest)
}

fn refresh(p: &mut Project, dir: &Path) -> Res<()> {
    let mut left = BUDGET;
    let sources = p
        .icon
        .iter_mut()
        .chain(p.shots.iter_mut().flat_map(|s| {
            std::iter::once(&mut s.src)
                .chain(s.tablet.iter_mut())
                .chain(s.laptop.iter_mut())
        }))
        .chain(p.watch_shots.iter_mut());
    for s in sources {
        if s.name.contains(['/', '\\', ':']) || s.name == ".." {
            return Err("Niedozwolona nazwa obrazu".into());
        }
        let path = dir.join(&s.name);
        if path.is_file() {
            *s = Source::load(&path, left)?;
        }
        left = left.checked_sub(s.pixels()).ok_or("Za dużo pikseli")?;
    }
    Ok(())
}
pub fn cli(args: &[String]) -> Res<()> {
    let usage="kadr export PLIK.kadr --out DIR [--images DIR] [--texts JSON] | kadr texts PLIK.kadr --out teksty.json | kadr sample --out demo.kadr";
    if args[0] == "--help" {
        println!("{usage}");
        return Ok(());
    }
    let value = |k: &str| {
        args.windows(2)
            .find(|a| a[0] == k)
            .map(|a| Path::new(&a[1]))
    };
    let out = value("--out").ok_or(usage)?;
    if args[0] == "sample" {
        if out.exists() {
            return Err("Plik istnieje".into());
        }
        return crate::demo::sample().save(out);
    }
    let mut p = Project::open(Path::new(args.get(1).ok_or(usage)?))?;
    if args[0] == "texts" {
        return template(&p, out);
    }
    if args[0] != "export" {
        return Err(usage.into());
    }
    if let Some(dir) = value("--images") {
        if !dir.is_dir() {
            return Err("Brak katalogu z obrazami".into());
        }
        refresh(&mut p, dir)?;
    }
    fs::create_dir_all(out).map_err(err)?;
    let path = if let Some(json) = value("--texts") {
        bundle(&p, json, out)?
    } else {
        export::export(&p, &export::items(&p), out)?
    };
    println!("{}", path.display());
    Ok(())
}
