use std::sync::mpsc::{self, Receiver};

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const RELEASES_API_URL: &str = "https://api.github.com/repos/Przemo320/kadr/releases/latest";
pub const RELEASES_PAGE_URL: &str = "https://github.com/Przemo320/kadr/releases";

#[derive(Clone, Debug)]
pub struct UpdateInfo {
    pub current: String,
    pub latest: String,
    pub available: bool,
    pub html_url: String,
    pub notes: String,
}

pub fn spawn_check(repaint: impl FnOnce() + Send + 'static) -> Receiver<Result<UpdateInfo, String>> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let res = fetch_latest();
        let _ = tx.send(res);
        repaint();
    });
    rx
}

pub fn is_newer(current: &str, latest: &str) -> bool {
    let parse = |s: &str| -> Vec<u64> {
        s.trim()
            .trim_start_matches(['v', 'V'])
            .split('.')
            .map(|p| {
                p.chars()
                    .take_while(|c| c.is_ascii_digit())
                    .collect::<String>()
                    .parse::<u64>()
                    .unwrap_or(0)
            })
            .collect()
    };
    let mut a = parse(current);
    let mut b = parse(latest);
    let n = a.len().max(b.len());
    a.resize(n, 0);
    b.resize(n, 0);
    b > a
}

fn fetch_latest() -> Result<UpdateInfo, String> {
    let mut cmd = std::process::Command::new(if cfg!(windows) { "curl.exe" } else { "curl" });
    cmd.args([
        "-fsSL",
        "--max-time",
        "10",
        "-H",
        &format!("User-Agent: Kadr/{APP_VERSION}"),
        "-H",
        "Accept: application/vnd.github+json",
        RELEASES_API_URL,
    ]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }

    let out = cmd
        .output()
        .map_err(|e| format!("Nie udało się uruchomić sprawdzania aktualizacji ({e})."))?;

    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        if err.contains("404") {
            return Err(
                "Nie znaleziono jeszcze opublikowanego wydania na GitHub Releases.".into(),
            );
        }
        return Err("Nie udało się połączyć z GitHub (brak sieci lub limit API).".into());
    }

    let val: serde_json::Value = serde_json::from_slice(&out.stdout)
        .map_err(|_| "Nieprawidłowa odpowiedź z GitHub API.".to_string())?;

    let latest = val
        .get("tag_name")
        .or_else(|| val.get("name"))
        .and_then(|v| v.as_str())
        .unwrap_or(APP_VERSION)
        .trim()
        .to_string();

    let html_url = val
        .get("html_url")
        .and_then(|v| v.as_str())
        .unwrap_or(RELEASES_PAGE_URL)
        .trim()
        .to_string();

    let notes = val
        .get("body")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .chars()
        .take(1200)
        .collect::<String>();

    let available = is_newer(APP_VERSION, &latest);
    Ok(UpdateInfo {
        current: APP_VERSION.to_string(),
        latest,
        available,
        html_url,
        notes,
    })
}

pub fn open_release_page(url: &str) {
    let target = if url.starts_with("https://github.com/") {
        url
    } else {
        RELEASES_PAGE_URL
    };
    let prog = if cfg!(windows) { "explorer.exe" } else { "xdg-open" };
    let _ = std::process::Command::new(prog).arg(target).spawn();
}

#[test]
fn semver_compare() {
    assert!(is_newer("1.0.0", "v1.0.1"));
    assert!(is_newer("1.0.0", "1.1.0"));
    assert!(is_newer("1.0.0", "2.0"));
    assert!(!is_newer("1.0.0", "v1.0.0"));
    assert!(!is_newer("1.2.0", "1.1.9"));
}
