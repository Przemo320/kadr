// Only the fields used by Kadr from aapt2 Resources.proto.
use crate::project::*;
use prost::Message;
use std::{fs::File, io::Read, path::Path};
#[derive(Message, Clone)]
struct Node {
    #[prost(message, optional, tag = "1")]
    el: Option<Element>,
}
#[derive(Message, Clone)]
struct Element {
    #[prost(string, tag = "3")]
    name: String,
    #[prost(message, repeated, tag = "4")]
    attrs: Vec<Attr>,
    #[prost(message, repeated, tag = "5")]
    children: Vec<Node>,
}
#[derive(Message, Clone)]
struct Attr {
    #[prost(string, tag = "2")]
    name: String,
    #[prost(string, tag = "3")]
    value: String,
    #[prost(message, optional, tag = "6")]
    item: Option<Item>,
}
#[derive(Message, Clone)]
struct Item {
    #[prost(message, optional, tag = "1")]
    reference: Option<Ref>,
    #[prost(message, optional, tag = "2")]
    text: Option<Text>,
    #[prost(message, optional, tag = "5")]
    file: Option<Text>,
}
#[derive(Message, Clone)]
struct Text {
    #[prost(string, tag = "1")]
    text: String,
}
#[derive(Message, Clone)]
struct Ref {
    #[prost(uint32, tag = "2")]
    id: u32,
}
#[derive(Message, Clone)]
struct Id {
    #[prost(uint32, tag = "1")]
    id: u32,
}
#[derive(Message, Clone)]
struct Table {
    #[prost(message, repeated, tag = "2")]
    packages: Vec<Package>,
}
#[derive(Message, Clone)]
struct Package {
    #[prost(message, optional, tag = "1")]
    id: Option<Id>,
    #[prost(message, repeated, tag = "3")]
    types: Vec<Type>,
}
#[derive(Message, Clone)]
struct Type {
    #[prost(message, optional, tag = "1")]
    id: Option<Id>,
    #[prost(message, repeated, tag = "3")]
    entries: Vec<Entry>,
}
#[derive(Message, Clone)]
struct Entry {
    #[prost(message, optional, tag = "1")]
    id: Option<Id>,
    #[prost(message, repeated, tag = "6")]
    values: Vec<Config>,
}
#[derive(Message, Clone)]
struct Config {
    #[prost(message, optional, tag = "2")]
    value: Option<Value>,
}
#[derive(Message, Clone)]
struct Value {
    #[prost(message, optional, tag = "4")]
    item: Option<Item>,
}

#[derive(Default)]
struct Meta {
    package: String,
    label: String,
    label_id: u32,
    icon_id: u32,
    files: Vec<String>,
}
impl Meta {
    fn attr(&mut self, tag: &str, name: &str, v: String, id: u32) {
        match (tag, name) {
            ("manifest", "package") => self.package = v,
            ("application", "label") => {
                self.label = v;
                self.label_id = id
            }
            ("application", "icon") => self.icon_id = id,
            _ => {}
        }
    }
    fn resource(&mut self, id: u32, v: String) {
        if id == self.label_id
            && !v.is_empty()
            && (self.label.is_empty() || self.label.starts_with('@'))
        {
            self.label = v.clone()
        }
        if id == self.icon_id && v.starts_with("res/") {
            self.files.push(v)
        }
    }
}
fn u16at(b: &[u8], i: usize) -> Option<usize> {
    Some(u16::from_le_bytes(b.get(i..i + 2)?.try_into().ok()?) as usize)
}
fn u32at(b: &[u8], i: usize) -> Option<usize> {
    Some(u32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?) as usize)
}
fn chunks(mut b: &[u8]) -> impl Iterator<Item = &[u8]> {
    std::iter::from_fn(move || {
        let n = u32at(b, 4)?;
        if n < 8 {
            return None;
        }
        let v = b.get(..n)?;
        b = &b[n..];
        Some(v)
    })
}
fn string(pool: &[u8], idx: usize) -> Option<String> {
    if idx >= u32at(pool, 8)? {
        return None;
    }
    let mut off = u32at(pool, 20)? + u32at(pool, u16at(pool, 2)? + idx * 4)?;
    if u32at(pool, 16)? & 256 != 0 {
        for _ in 0..2 {
            off += if *pool.get(off)? & 128 != 0 { 2 } else { 1 }
        }
        let bytes = pool.get(off..)?;
        let n = bytes.iter().take(4096).position(|x| *x == 0)?;
        Some(std::str::from_utf8(&bytes[..n]).ok()?.into())
    } else {
        let n = u16at(pool, off)?;
        if n > 4096 {
            return None;
        }
        off += 2;
        String::from_utf16(
            &pool
                .get(off..off + n * 2)?
                .chunks_exact(2)
                .map(|p| u16::from_le_bytes([p[0], p[1]]))
                .collect::<Vec<_>>(),
        )
        .ok()
    }
}
fn axml(b: &[u8]) -> Option<Meta> {
    let mut meta = Meta::default();
    let mut pool = &[][..];
    for c in chunks(b.get(8..)?) {
        match u16at(c, 0)? {
            1 => pool = c,
            0x102 => {
                let tag = string(pool, u32at(c, 20)?)?;
                if tag != "manifest" && tag != "application" {
                    continue;
                }
                let stride = u16at(c, 26)?;
                if stride < 20 {
                    return None;
                }
                for i in 0..u16at(c, 28)?.min(1024) {
                    let a = 16 + u16at(c, 24)? + stride * i;
                    let name = string(pool, u32at(c, a + 4)?)?;
                    let t = *c.get(a + 15)?;
                    let data = u32at(c, a + 16)?;
                    let val = string(pool, if t == 3 { data } else { u32at(c, a + 8)? })
                        .unwrap_or_default();
                    meta.attr(&tag, &name, val, if t == 1 { data as u32 } else { 0 });
                }
                if tag == "application" {
                    break;
                }
            }
            _ => {}
        }
    }
    Some(meta)
}
fn resources(b: &[u8], meta: &mut Meta) -> Option<()> {
    let mut pool = &[][..];
    for p in chunks(b.get(u16at(b, 2)?..)?) {
        if u16at(p, 0)? == 1 {
            pool = p;
            continue;
        }
        if u16at(p, 0)? != 0x200 {
            continue;
        }
        let pkg = u32at(p, 8)?;
        for t in chunks(p.get(u16at(p, 2)?..)?) {
            if u16at(t, 0)? != 0x201 {
                continue;
            }
            for id in [meta.label_id, meta.icon_id] {
                if (id >> 24) as usize != pkg || ((id >> 16) & 255) as u8 != *t.get(8)? {
                    continue;
                }
                let idx = (id & 65535) as usize;
                let count = u32at(t, 12)?;
                let h = u16at(t, 2)?;
                let flags = *t.get(9)?;
                let offset = if flags & 1 != 0 {
                    let Some(i) = (0..count.min(65536)).find(|i| u16at(t, h + 4 * i) == Some(idx))
                    else {
                        continue;
                    };
                    u16at(t, h + 4 * i + 2)? * 4
                } else if idx >= count {
                    continue;
                } else if flags & 2 != 0 {
                    let x = u16at(t, h + 2 * idx)?;
                    if x == 65535 {
                        continue;
                    }
                    x * 4
                } else {
                    let x = u32at(t, h + 4 * idx)?;
                    if x == 0xffffffff {
                        continue;
                    }
                    x
                };
                let e = u32at(t, 16)? + offset;
                let f = u16at(t, e + 2)?;
                if f & 1 != 0 {
                    continue;
                }
                let (kind, data) = if f & 8 != 0 {
                    (f >> 8, u32at(t, e + 4)?)
                } else {
                    let v = e + u16at(t, e)?;
                    (*t.get(v + 3)? as usize, u32at(t, v + 4)?)
                };
                if kind == 3 {
                    if let Some(s) = string(pool, data) {
                        meta.resource(id, s)
                    }
                }
            }
        }
    }
    Some(())
}
fn read(z: &mut zip::ZipArchive<File>, name: &str, limit: u64) -> Res<Vec<u8>> {
    let f = z.by_name(name).map_err(err)?;
    if f.size() > limit {
        return Err("Za duży zasób Android".into());
    }
    let mut b = Vec::new();
    f.take(limit + 1).read_to_end(&mut b).map_err(err)?;
    if b.len() as u64 > limit {
        return Err("Za duży zasób".into());
    }
    Ok(b)
}
pub fn import(path: &Path, p: &mut Project) -> Res<String> {
    let mut z = zip::ZipArchive::new(File::open(path).map_err(err)?).map_err(err)?;
    let bundle = z
        .file_names()
        .any(|n| n == "base/manifest/AndroidManifest.xml");
    let mut meta = if bundle {
        let root =
            Node::decode(read(&mut z, "base/manifest/AndroidManifest.xml", 4 << 20)?.as_slice())
                .map_err(err)?
                .el
                .ok_or("Brak manifestu")?;
        let mut m = Meta::default();
        for e in std::iter::once(&root).chain(root.children.iter().filter_map(|x| x.el.as_ref())) {
            for a in &e.attrs {
                m.attr(
                    &e.name,
                    &a.name,
                    a.value.clone(),
                    a.item
                        .as_ref()
                        .and_then(|i| i.reference.as_ref())
                        .map_or(0, |r| r.id),
                )
            }
        }
        if let Ok(b) = read(&mut z, "base/resources.pb", 32 << 20) {
            for pkg in Table::decode(b.as_slice()).map_err(err)?.packages {
                let hi = pkg.id.unwrap_or_default().id << 24;
                for ty in pkg.types {
                    let mid = ty.id.unwrap_or_default().id << 16;
                    for e in ty.entries {
                        let id = hi | mid | e.id.unwrap_or_default().id;
                        if id == m.label_id || id == m.icon_id {
                            for v in e.values {
                                if let Some(i) = v.value.and_then(|v| v.item) {
                                    if let Some(s) = i.text.or(i.file) {
                                        m.resource(id, s.text)
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        m
    } else {
        let mut m = axml(&read(&mut z, "AndroidManifest.xml", 4 << 20)?)
            .ok_or("Nieprawidłowy manifest APK")?;
        if let Ok(b) = read(&mut z, "resources.arsc", 64 << 20) {
            resources(&b, &mut m);
        }
        m
    };
    if meta.package.is_empty() || meta.package.len() > 255 {
        return Err("Nie rozpoznano pakietu aplikacji".into());
    }
    if meta.label.is_empty() || meta.label.starts_with('@') {
        meta.label = meta.package.split('.').next_back().unwrap_or("").into()
    }
    if meta.label.chars().count() > 80 {
        return Err("Nazwa aplikacji przekracza 80 znaków".into());
    }
    let mut icons = Vec::new();
    for name in z.file_names() {
        let n = name.strip_prefix("base/").unwrap_or(name);
        if !n.starts_with("res/") || !(n.ends_with(".png") || n.ends_with(".webp")) {
            continue;
        }
        let exact = meta.files.iter().any(|s| s == n);
        if exact
            || n.ends_with("/ic_launcher.png")
            || n.ends_with("/ic_launcher.webp")
            || n.contains("/launcher_icon.")
        {
            let density = ["xxxhdpi", "xxhdpi", "xhdpi", "hdpi", "mdpi"]
                .iter()
                .position(|v| n.contains(v))
                .unwrap_or(5);
            icons.push((!exact, density, name.to_string()));
        }
    }
    icons.sort();
    let icon = icons.into_iter().take(8).find_map(|(_, _, name)| {
        Source::new(
            name.rsplit('/').next()?.into(),
            read(&mut z, &name, 8 << 20).ok()?,
            BUDGET,
        )
        .ok()
    });
    p.clear_sample();
    p.style.app = meta.label;
    p.style.package = meta.package;
    let mut msg = p.style.package.clone();
    if let Some(icon) = icon.filter(|i| p.used() + i.pixels() <= BUDGET) {
        p.style.color = Some(crate::render::accent(&icon.img));
        p.icon = Some(icon);
    } else {
        msg.push_str(" — brak obsługiwanej ikony rastrowej, dodaj PNG")
    }
    Ok(msg)
}

#[test]
fn bundle_metadata_and_icon() {
    use std::io::Write;
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("test.aab");
    let mut z = zip::ZipWriter::new(File::create(&path).unwrap());
    let application = Element {
        name: "application".into(),
        attrs: vec![Attr {
            name: "label".into(),
            value: "Kadr Test".into(),
            ..Default::default()
        }],
        ..Default::default()
    };
    let root = Node {
        el: Some(Element {
            name: "manifest".into(),
            attrs: vec![Attr {
                name: "package".into(),
                value: "pl.kadr.test".into(),
                ..Default::default()
            }],
            children: vec![Node {
                el: Some(application),
            }],
        }),
    };
    z.start_file(
        "base/manifest/AndroidManifest.xml",
        zip::write::SimpleFileOptions::default(),
    )
    .unwrap();
    z.write_all(&root.encode_to_vec()).unwrap();
    z.start_file(
        "base/res/mipmap-xxxhdpi/ic_launcher.png",
        zip::write::SimpleFileOptions::default(),
    )
    .unwrap();
    z.write_all(&crate::demo::logo(128).encode_png().unwrap())
        .unwrap();
    z.finish().unwrap();
    let mut p = Project::default();
    import(&path, &mut p).unwrap();
    assert_eq!(p.style.package, "pl.kadr.test");
    assert_eq!(p.style.app, "Kadr Test");
    assert!(p.icon.is_some() && p.style.color.is_some());
}

#[test]
fn apk_binary_manifest() {
    let mut pool = vec![0u8; 28];
    pool[0] = 1;
    pool[2] = 28;
    pool[8] = 6;
    pool[17] = 1;
    pool[20] = 52;
    let mut data = vec![];
    for text in [
        "manifest",
        "package",
        "pl.test",
        "application",
        "label",
        "Test",
    ] {
        pool.extend_from_slice(&(data.len() as u32).to_le_bytes());
        data.extend([text.len() as u8; 2]);
        data.extend_from_slice(text.as_bytes());
        data.push(0)
    }
    pool.extend(data);
    let len = pool.len() as u32;
    pool[4..8].copy_from_slice(&len.to_le_bytes());
    let mut xml = vec![3, 0, 8, 0, 0, 0, 0, 0];
    xml.extend(pool);
    for i in [0u8, 3] {
        let mut el = vec![0; 56];
        el[0] = 2;
        el[1] = 1;
        el[2] = 16;
        el[4] = 56;
        el[20] = i;
        el[24] = 20;
        el[26] = 20;
        el[28] = 1;
        el[40] = i + 1;
        el[51] = 3;
        el[52] = i + 2;
        xml.extend(el);
    }
    let meta = axml(&xml).unwrap();
    assert_eq!(meta.package, "pl.test");
    assert_eq!(meta.label, "Test");
}
