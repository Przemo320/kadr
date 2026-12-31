use serde::{Deserialize, Serialize};
use std::{
    fs::File,
    io::{Cursor, Read, Write},
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    },
};
use tiny_skia::{IntSize, Pixmap};

pub type Res<T> = Result<T, String>;
pub fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
pub const MAX: usize = 8;
const FILE_LIMIT: usize = 32 * 1024 * 1024;
const PIXEL_LIMIT: u64 = 18_000_000;
pub const BUDGET: u64 = 240_000_000;
static NEXT_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Clone)]
pub struct Source {
    pub id: u64,
    pub name: String,
    pub img: Arc<Pixmap>,
    pub raw: Arc<Vec<u8>>,
}
impl Source {
    pub fn new_id(&mut self) {
        self.id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    }
    pub fn pixels(&self) -> u64 {
        self.img.width() as u64 * self.img.height() as u64
    }
    pub fn square(&self) -> bool {
        self.img.width() == self.img.height()
    }
    pub fn size(&self) -> String {
        format!("{} × {}", self.img.width(), self.img.height())
    }
    pub fn opaque(&self) -> bool {
        self.img.pixels().iter().all(|c| c.alpha() == 255)
    }
    pub fn new(name: String, raw: Vec<u8>, remaining: u64) -> Res<Self> {
        if raw.len() > FILE_LIMIT {
            return Err("Plik przekracza 32 MB".into());
        }
        let reader = || {
            image::ImageReader::new(Cursor::new(&raw))
                .with_guessed_format()
                .map_err(err)
        };
        let (w, h) = reader()?
            .into_dimensions()
            .map_err(|_| "Nie rozpoznano obrazu. Użyj PNG, JPG, WebP, BMP lub ICO.")?;
        let px = w as u64 * h as u64;
        if w.min(h) == 0 || w.max(h) > 10000 || px > PIXEL_LIMIT || w.max(h) > 12 * w.min(h) {
            return Err("Nieobsługiwane wymiary obrazu (limit 18 Mpx, proporcje do 12:1)".into());
        }
        if px > remaining {
            return Err("Projekt przekracza limit 240 Mpx. Zmniejsz obrazy źródłowe.".into());
        }
        let mut r = reader()?;
        let mut limits = image::Limits::default();
        limits.max_alloc = Some(256 * 1024 * 1024);
        r.limits(limits);
        let mut dec = r.into_decoder().map_err(err)?;
        let orientation = image::ImageDecoder::orientation(&mut dec).ok();
        let mut decoded = image::DynamicImage::from_decoder(dec).map_err(err)?;
        if let Some(o) = orientation {
            decoded.apply_orientation(o)
        }
        let mut data = decoded.into_rgba8();
        let (w, h) = data.dimensions();
        for p in data.pixels_mut() {
            let a = p[3] as u16;
            if a < 255 {
                for c in &mut p.0[..3] {
                    *c = ((*c as u16 * a + 127) / 255) as u8;
                }
            }
        }
        let pm = Pixmap::from_vec(
            data.into_raw(),
            IntSize::from_wh(w, h).ok_or("Pusty obraz")?,
        )
        .ok_or("Niepoprawny obraz")?;
        Ok(Self {
            id: NEXT_ID.fetch_add(1, Ordering::Relaxed),
            name,
            img: Arc::new(pm),
            raw: Arc::new(raw),
        })
    }
    pub fn load(path: &Path, rem: u64) -> Res<Self> {
        let mut raw = Vec::new();
        File::open(path)
            .map_err(err)?
            .take(FILE_LIMIT as u64 + 1)
            .read_to_end(&mut raw)
            .map_err(err)?;
        Self::new(
            path.file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into(),
            raw,
            rem,
        )
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Debug)]
pub enum Target {
    Phone,
    Tablet,
    Laptop,
    Watch,
}
impl Target {
    pub const ALL: [Self; 4] = [Self::Phone, Self::Tablet, Self::Laptop, Self::Watch];
    pub fn size(self, st: &Style) -> (u32, u32) {
        match self {
            Self::Phone => {
                if st.phone_landscape {
                    (1920, 1080)
                } else {
                    (1080, 1920)
                }
            }
            Self::Tablet => {
                if st.tablet_portrait {
                    (1200, 1920)
                } else {
                    (1920, 1200)
                }
            }
            Self::Laptop => (1920, 1080),
            Self::Watch => (512, 512),
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Phone => "Telefon",
            Self::Tablet => "Tablet",
            Self::Laptop => "Laptop",
            Self::Watch => "Wear OS",
        }
    }
    pub fn dir(self) -> &'static str {
        match self {
            Self::Phone => "telefon",
            Self::Tablet => "tablet",
            Self::Laptop => "laptop",
            Self::Watch => "wear-os",
        }
    }
    pub fn prefix(self) -> &'static str {
        match self {
            Self::Phone => "telefon",
            Self::Tablet => "tablet",
            Self::Laptop => "laptop",
            Self::Watch => "wear",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
pub struct Targets {
    pub phone: bool,
    pub tablet: bool,
    pub laptop: bool,
    pub watch: bool,
}
impl Default for Targets {
    fn default() -> Self {
        Self {
            phone: true,
            tablet: true,
            laptop: true,
            watch: false,
        }
    }
}
impl Targets {
    pub fn get(self, t: Target) -> bool {
        match t {
            Target::Phone => self.phone,
            Target::Tablet => self.tablet,
            Target::Laptop => self.laptop,
            Target::Watch => self.watch,
        }
    }
    pub fn toggle(&mut self, t: Target) {
        match t {
            Target::Phone => self.phone = !self.phone,
            Target::Tablet => self.tablet = !self.tablet,
            Target::Laptop => self.laptop = !self.laptop,
            Target::Watch => self.watch = !self.watch,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum View {
    Shot,
    Banner,
    Icon,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Style {
    #[serde(default)]
    pub package: String,
    pub app: String,
    pub slogan: String,
    pub template: usize,
    pub color: Option<[u8; 3]>,
    #[serde(default)]
    pub targets: Targets,
    #[serde(default)]
    pub phone_landscape: bool,
    #[serde(default)]
    pub tablet_portrait: bool,
    pub frame: bool,
    pub below: bool,
    pub font: usize,
    pub banner_image: bool,
    pub banner_index: usize,
    pub icon_margin: u8,
    pub icon_bg: Option<[u8; 3]>,
    pub demo: bool,
}
impl Default for Style {
    fn default() -> Self {
        Self {
            package: String::new(),
            app: String::new(),
            slogan: String::new(),
            template: 0,
            color: None,
            targets: Targets::default(),
            phone_landscape: false,
            tablet_portrait: false,
            frame: true,
            below: false,
            font: 0,
            banner_image: true,
            banner_index: 0,
            icon_margin: 0,
            icon_bg: None,
            demo: false,
        }
    }
}

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CopyText {
    pub title: String,
    pub sub: String,
}

#[derive(Clone)]
pub struct Shot {
    pub src: Source,
    pub tablet: Option<Source>,
    pub laptop: Option<Source>,
    pub text: CopyText,
}
impl Shot {
    pub fn new(src: Source, text: CopyText) -> Self {
        Self {
            src,
            tablet: None,
            laptop: None,
            text,
        }
    }
    pub fn for_target(&self, target: Target) -> (&Source, bool) {
        match target {
            Target::Tablet => match &self.tablet {
                Some(s) => (s, true),
                None => (&self.src, false),
            },
            Target::Laptop => match &self.laptop {
                Some(s) => (s, true),
                None => (&self.src, false),
            },
            _ => (&self.src, true),
        }
    }
    pub fn override_ref(&self, target: Target) -> Option<&Source> {
        match target {
            Target::Tablet => self.tablet.as_ref(),
            Target::Laptop => self.laptop.as_ref(),
            _ => None,
        }
    }
    pub fn set_override(&mut self, target: Target, src: Option<Source>) {
        match target {
            Target::Tablet => self.tablet = src,
            Target::Laptop => self.laptop = src,
            _ => {}
        }
    }
    pub fn all_sources(&self) -> impl Iterator<Item = &Source> {
        std::iter::once(&self.src)
            .chain(self.tablet.iter())
            .chain(self.laptop.iter())
    }
}

#[derive(Clone, Default)]
pub struct Project {
    pub style: Style,
    pub icon: Option<Source>,
    pub shots: Vec<Shot>,
    pub watch_shots: Vec<Source>,
}

#[derive(Serialize, Deserialize)]
struct ShotMeta {
    name: String,
    #[serde(default)]
    tablet: Option<String>,
    #[serde(default)]
    laptop: Option<String>,
    text: CopyText,
}
#[derive(Serialize, Deserialize)]
struct Header {
    style: Style,
    icon: Option<String>,
    shots: Vec<ShotMeta>,
    #[serde(default)]
    watch_shots: Vec<String>,
}

// Wsteczna kompatybilność dla plików zapisanych w wersji 1.
#[derive(Deserialize)]
enum ModeV1 {
    Portrait,
    Landscape,
    Watch,
}
#[derive(Deserialize)]
struct StyleV1 {
    app: String,
    slogan: String,
    template: usize,
    color: Option<[u8; 3]>,
    mode: ModeV1,
    frame: bool,
    below: bool,
    font: usize,
    banner_image: bool,
    banner_index: usize,
    icon_margin: u8,
    icon_bg: Option<[u8; 3]>,
    demo: bool,
}
#[derive(Deserialize)]
struct HeaderV1 {
    style: StyleV1,
    icon: Option<String>,
    shots: Vec<(String, CopyText)>,
}

const MAGIC_V1: &[u8; 8] = b"KADR\x01\x00\r\n";
const MAGIC_V2: &[u8; 8] = b"KADR\x02\x00\r\n";

fn write_blob(w: &mut impl Write, data: &[u8]) -> Res<()> {
    w.write_all(&(data.len() as u32).to_le_bytes())
        .map_err(err)?;
    w.write_all(data).map_err(err)
}
fn read_blob(r: &mut impl Read, limit: usize) -> Res<Vec<u8>> {
    let mut b = [0; 4];
    r.read_exact(&mut b).map_err(err)?;
    let n = u32::from_le_bytes(b) as usize;
    if n > limit || n == 0 {
        return Err("Nieprawidłowa długość danych projektu".into());
    }
    let mut v = vec![0; n];
    r.read_exact(&mut v).map_err(err)?;
    Ok(v)
}

fn validate_style(st: &Style, shots_len: usize) -> Res<()> {
    if st.template >= crate::render::NAMES.len()
        || st.font >= crate::draw::FONT_COUNT
        || st.icon_margin > 35
        || st.banner_index >= shots_len.max(1)
        || st.app.chars().count() > 80
        || st.slogan.chars().count() > 140
    {
        return Err("Nieprawidłowe ustawienia projektu.".into());
    }
    Ok(())
}

impl Project {
    pub fn all_sources(&self) -> impl Iterator<Item = &Source> {
        self.icon
            .iter()
            .chain(self.shots.iter().flat_map(|s| s.all_sources()))
            .chain(self.watch_shots.iter())
    }
    pub fn used(&self) -> u64 {
        self.all_sources().map(Source::pixels).sum()
    }
    pub fn clear_sample(&mut self) {
        if self.style.demo {
            let mut style = self.style.clone();
            style.demo = false;
            style.app.clear();
            style.slogan.clear();
            style.banner_index = 0;
            *self = Self {
                style,
                ..Default::default()
            };
        }
    }
    pub fn remove(&mut self, index: usize) {
        self.shots.remove(index);
        let b = &mut self.style.banner_index;
        if *b >= index {
            *b = b.saturating_sub(1)
        }
    }
    pub fn swap(&mut self, a: usize, b: usize) {
        self.shots.swap(a, b);
        let x = &mut self.style.banner_index;
        if *x == a {
            *x = b
        } else if *x == b {
            *x = a
        }
    }
    pub fn remove_watch(&mut self, index: usize) {
        self.watch_shots.remove(index);
    }
    pub fn swap_watch(&mut self, a: usize, b: usize) {
        self.watch_shots.swap(a, b);
    }
    pub fn save(&self, path: &Path) -> Res<()> {
        validate_style(&self.style, self.shots.len())?;
        if self.shots.len() > MAX
            || self.watch_shots.len() > MAX
            || self.used() > BUDGET
            || self
                .shots
                .iter()
                .any(|s| s.text.title.chars().count() > 80 || s.text.sub.chars().count() > 140)
        {
            return Err("Przekroczono limity projektu lub podpisów.".into());
        }
        let h = Header {
            style: self.style.clone(),
            icon: self.icon.as_ref().map(|s| s.name.clone()),
            shots: self
                .shots
                .iter()
                .map(|s| ShotMeta {
                    name: s.src.name.clone(),
                    tablet: s.tablet.as_ref().map(|t| t.name.clone()),
                    laptop: s.laptop.as_ref().map(|l| l.name.clone()),
                    text: s.text.clone(),
                })
                .collect(),
            watch_shots: self.watch_shots.iter().map(|s| s.name.clone()).collect(),
        };
        let mut f = tempfile::NamedTempFile::new_in(path.parent().unwrap_or(Path::new(".")))
            .map_err(err)?;
        f.write_all(MAGIC_V2).map_err(err)?;
        write_blob(&mut f, &serde_json::to_vec(&h).map_err(err)?)?;
        for s in self.all_sources() {
            write_blob(&mut f, &s.raw)?
        }
        f.as_file().sync_all().map_err(err)?;
        f.persist(path).map_err(err)?;
        Ok(())
    }
    pub fn open(path: &Path) -> Res<Self> {
        let mut file = File::open(path).map_err(err)?;
        let mut magic = [0; 8];
        file.read_exact(&mut magic).map_err(err)?;
        if &magic == MAGIC_V1 {
            return Self::open_v1(&mut file);
        }
        if &magic != MAGIC_V2 {
            return Err("To nie jest obsługiwany projekt Kadr.".into());
        }
        let h: Header = serde_json::from_slice(&read_blob(&mut file, 256 * 1024)?).map_err(err)?;
        validate_style(&h.style, h.shots.len())?;
        if h.shots.len() > MAX
            || h.watch_shots.len() > MAX
            || h.watch_shots.iter().any(|n| n.len() > 4096)
            || h.shots.iter().any(|s| {
                s.name.len() > 4096
                    || s.tablet.as_ref().is_some_and(|n| n.len() > 4096)
                    || s.laptop.as_ref().is_some_and(|n| n.len() > 4096)
                    || s.text.title.chars().count() > 80
                    || s.text.sub.chars().count() > 140
            })
        {
            return Err("Nieprawidłowe ustawienia projektu.".into());
        }
        let mut remaining = BUDGET;
        let mut source = |name| -> Res<Source> {
            let s = Source::new(name, read_blob(&mut file, FILE_LIMIT)?, remaining)?;
            remaining -= s.pixels();
            Ok(s)
        };
        let icon = h.icon.map(&mut source).transpose()?;
        let mut shots = Vec::with_capacity(h.shots.len());
        for meta in h.shots {
            let src = source(meta.name)?;
            let tablet = meta.tablet.map(&mut source).transpose()?;
            let laptop = meta.laptop.map(&mut source).transpose()?;
            shots.push(Shot {
                src,
                tablet,
                laptop,
                text: meta.text,
            });
        }
        let mut watch_shots = Vec::with_capacity(h.watch_shots.len());
        for name in h.watch_shots {
            watch_shots.push(source(name)?);
        }
        Ok(Self {
            style: h.style,
            icon,
            shots,
            watch_shots,
        })
    }
    fn open_v1(file: &mut File) -> Res<Self> {
        let h: HeaderV1 = serde_json::from_slice(&read_blob(file, 128 * 1024)?).map_err(err)?;
        let is_watch = matches!(h.style.mode, ModeV1::Watch);
        let style = Style {
            package: String::new(),
            app: h.style.app,
            slogan: h.style.slogan,
            template: h.style.template,
            color: h.style.color,
            targets: if is_watch {
                Targets {
                    phone: false,
                    tablet: false,
                    laptop: false,
                    watch: true,
                }
            } else {
                Targets::default()
            },
            phone_landscape: matches!(h.style.mode, ModeV1::Landscape),
            tablet_portrait: false,
            frame: h.style.frame,
            below: h.style.below,
            font: h.style.font,
            banner_image: h.style.banner_image,
            banner_index: if is_watch { 0 } else { h.style.banner_index },
            icon_margin: h.style.icon_margin,
            icon_bg: h.style.icon_bg,
            demo: h.style.demo,
        };
        validate_style(&style, if is_watch { 0 } else { h.shots.len() })?;
        if h.shots.len() > MAX
            || h.shots.iter().any(|(n, t)| {
                n.len() > 4096 || t.title.chars().count() > 80 || t.sub.chars().count() > 140
            })
        {
            return Err("Nieprawidłowe ustawienia projektu.".into());
        }
        let mut remaining = BUDGET;
        let mut source = |name| -> Res<Source> {
            let s = Source::new(name, read_blob(file, FILE_LIMIT)?, remaining)?;
            remaining -= s.pixels();
            Ok(s)
        };
        let icon = h.icon.map(&mut source).transpose()?;
        let mut shots = vec![];
        let mut watch_shots = vec![];
        for (name, text) in h.shots {
            let src = source(name)?;
            if is_watch {
                watch_shots.push(src);
            } else {
                shots.push(Shot::new(src, text));
            }
        }
        Ok(Self {
            style,
            icon,
            shots,
            watch_shots,
        })
    }
}

pub fn safe_name(name: &str) -> String {
    let n: String = name
        .chars()
        .filter(|c| c.is_alphanumeric() || ['-', '_', ' '].contains(c))
        .take(48)
        .collect();
    let n = n.trim();
    if n.is_empty() {
        "Projekt".into()
    } else {
        n.to_owned()
    }
}
pub fn with_ext(path: PathBuf) -> PathBuf {
    if path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("kadr"))
    {
        path
    } else {
        let mut p = path.into_os_string();
        p.push(".kadr");
        p.into()
    }
}
