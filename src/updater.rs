use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use std::time::Duration;

pub const APP_VERSION: &str = env!("KADR_APP_VERSION");
pub const RELEASES_API_URL: &str = "https://api.github.com/repos/Przemo320/kadr/releases/latest";
pub const RELEASES_PAGE_URL: &str = "https://github.com/Przemo320/kadr/releases";
const UNINSTALL_REG_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\Kadr";

#[derive(Clone, Debug)]
pub struct UpdateInfo {
    pub current: String,
    pub latest: String,
    pub available: bool,
    pub html_url: String,
    pub notes: String,
    pub asset_name: Option<String>,
    pub asset_url: Option<String>,
    pub asset_size: u64,
    pub sha256_url: Option<String>,
}

#[derive(Clone, Debug)]
pub enum InstallProgress {
    Downloading { done: u64, total: u64 },
    Verifying,
    Extracting,
    Installing,
    Done(PathBuf),
    Error(String),
}

impl InstallProgress {
    pub fn is_busy(&self) -> bool {
        matches!(
            self,
            Self::Downloading { .. } | Self::Verifying | Self::Extracting | Self::Installing
        )
    }
}

pub fn spawn_check(
    repaint: impl FnOnce() + Send + 'static,
) -> Receiver<Result<UpdateInfo, String>> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let res = fetch_latest();
        let _ = tx.send(res);
        repaint();
    });
    rx
}

pub fn spawn_install(
    info: UpdateInfo,
    repaint: impl Fn() + Send + Sync + 'static,
) -> Receiver<InstallProgress> {
    let (tx, rx) = mpsc::channel();
    let repaint = Arc::new(repaint);
    std::thread::spawn(move || {
        let emit = |p: InstallProgress| {
            let _ = tx.send(p);
            repaint();
        };
        if let Err(err) = run_install(&info, &emit) {
            emit(InstallProgress::Error(err));
        }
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

fn is_allowed_github_download(url: &str) -> bool {
    url.starts_with("https://github.com/")
        || url.starts_with("https://objects.githubusercontent.com/")
}

fn pick_release_assets(
    val: &serde_json::Value,
) -> (Option<String>, Option<String>, u64, Option<String>) {
    let mut asset_name = None;
    let mut asset_url = None;
    let mut asset_size = 0u64;
    let mut sha256_url = None;

    if let Some(assets) = val.get("assets").and_then(|v| v.as_array()) {
        for a in assets {
            let name = a.get("name").and_then(|v| v.as_str()).unwrap_or("").trim();
            let url = a
                .get("browser_download_url")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim();
            if name.is_empty() || !is_allowed_github_download(url) {
                continue;
            }
            let lower = name.to_ascii_lowercase();
            if lower.starts_with("kadr-portable-") && lower.ends_with(".exe") {
                asset_name = Some(name.to_string());
                asset_url = Some(url.to_string());
                asset_size = a.get("size").and_then(|v| v.as_u64()).unwrap_or(0);
            } else if lower == "sha256sums.txt" {
                sha256_url = Some(url.to_string());
            }
        }
    }
    (asset_name, asset_url, asset_size, sha256_url)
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
    hide_window(&mut cmd);

    let out = cmd
        .output()
        .map_err(|e| format!("Nie udało się uruchomić sprawdzania aktualizacji ({e})."))?;

    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        if err.contains("404") {
            return Err("Nie znaleziono jeszcze opublikowanego wydania na GitHub Releases.".into());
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

    let (asset_name, asset_url, asset_size, sha256_url) = pick_release_assets(&val);
    let available = is_newer(APP_VERSION, &latest);
    Ok(UpdateInfo {
        current: APP_VERSION.to_string(),
        latest,
        available,
        html_url,
        notes,
        asset_name,
        asset_url,
        asset_size,
        sha256_url,
    })
}

fn hide_window(cmd: &mut std::process::Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    #[cfg(not(windows))]
    let _ = cmd;
}

fn sanitize_ver(v: &str) -> String {
    let s: String = v
        .trim()
        .trim_start_matches(['v', 'V'])
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '.' || *c == '-' || *c == '_')
        .collect();
    if s.is_empty() {
        "latest".to_string()
    } else {
        s
    }
}

fn download_file_with_progress(
    url: &str,
    dest: &Path,
    total_bytes: u64,
    emit: &impl Fn(InstallProgress),
) -> Result<(), String> {
    if !is_allowed_github_download(url) {
        return Err("Niedozwolony adres pobierania aktualizacji.".into());
    }
    let _ = std::fs::remove_file(dest);
    emit(InstallProgress::Downloading {
        done: 0,
        total: total_bytes,
    });

    let done_flag = Arc::new(AtomicBool::new(false));
    let url_s = url.to_string();
    let dest_p = dest.to_path_buf();
    let flag_bg = Arc::clone(&done_flag);

    let handle = std::thread::spawn(move || -> Result<(), String> {
        let mut cmd = std::process::Command::new(if cfg!(windows) { "curl.exe" } else { "curl" });
        cmd.args([
            "-fSL",
            "--max-time",
            "300",
            "-H",
            &format!("User-Agent: Kadr/{APP_VERSION}"),
            "-o",
        ]);
        cmd.arg(&dest_p);
        cmd.arg(&url_s);
        hide_window(&mut cmd);
        let out = cmd
            .output()
            .map_err(|e| format!("Nie udało się pobrać aktualizacji ({e})."))?;
        flag_bg.store(true, Ordering::Release);
        if !out.status.success() {
            return Err("Pobieranie pliku aktualizacji z GitHub nie powiodło się.".into());
        }
        Ok(())
    });

    while !done_flag.load(Ordering::Acquire) {
        let cur = std::fs::metadata(dest).map(|m| m.len()).unwrap_or(0);
        emit(InstallProgress::Downloading {
            done: cur,
            total: total_bytes,
        });
        std::thread::sleep(Duration::from_millis(120));
    }

    handle
        .join()
        .map_err(|_| "Wątek pobierania aktualizacji został przerwany.".to_string())??;

    let final_len = std::fs::metadata(dest)
        .map(|m| m.len())
        .map_err(|e| format!("Brak pobranego pliku aktualizacji ({e})."))?;
    if final_len == 0 {
        return Err("Pobrany plik aktualizacji jest pusty.".into());
    }
    if total_bytes > 0 && final_len != total_bytes {
        return Err(format!(
            "Rozmiar pobranego pliku nie zgadza się ({final_len} B zamiast {total_bytes} B)."
        ));
    }
    emit(InstallProgress::Downloading {
        done: final_len,
        total: final_len,
    });
    Ok(())
}

fn verify_pe_magic(path: &Path) -> Result<(), String> {
    let mut f = std::fs::File::open(path)
        .map_err(|e| format!("Nie udało się odczytać pliku EXE ({e})."))?;
    let mut buf = [0u8; 2];
    f.read_exact(&mut buf)
        .map_err(|_| "Pobrany plik nie jest prawidłowym programem Windows (EXE).".to_string())?;
    if &buf != b"MZ" {
        return Err("Pobrany plik nie jest prawidłowym programem Windows (EXE).".into());
    }
    Ok(())
}

fn parse_sha256_sum(sums_text: &str, file_name: &str) -> Option<String> {
    let target = file_name.trim().to_ascii_lowercase();
    for line in sums_text.lines() {
        let t = line.trim();
        if t.is_empty() {
            continue;
        }
        let mut parts = t.splitn(2, char::is_whitespace);
        let hash = parts.next()?.trim();
        let rest = parts.next()?.trim().trim_start_matches('*').trim();
        if hash.len() == 64
            && hash.bytes().all(|b| b.is_ascii_hexdigit())
            && rest.to_ascii_lowercase() == target
        {
            return Some(hash.to_ascii_lowercase());
        }
    }
    None
}

fn parse_certutil_sha256(stdout: &str) -> Option<String> {
    for line in stdout.lines() {
        let compact: String = line.chars().filter(|c| !c.is_whitespace()).collect();
        if compact.len() == 64 && compact.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Some(compact.to_ascii_lowercase());
        }
    }
    None
}

fn compute_sha256(path: &Path) -> Result<String, String> {
    #[cfg(windows)]
    {
        let mut cmd = std::process::Command::new("certutil.exe");
        cmd.arg("-hashfile").arg(path).arg("SHA256");
        hide_window(&mut cmd);
        let out = cmd
            .output()
            .map_err(|e| format!("Nie udało się uruchomić weryfikacji SHA-256 ({e})."))?;
        if !out.status.success() {
            return Err("Weryfikacja SHA-256 zakończyła się błędem.".into());
        }
        parse_certutil_sha256(&String::from_utf8_lossy(&out.stdout))
            .ok_or_else(|| "Nie udało się odczytać sumy SHA-256 pobranego pliku.".into())
    }
    #[cfg(not(windows))]
    {
        let out = std::process::Command::new("sha256sum")
            .arg(path)
            .output()
            .map_err(|e| format!("Nie udało się uruchomić sha256sum ({e})."))?;
        if !out.status.success() {
            return Err("Weryfikacja SHA-256 zakończyła się błędem.".into());
        }
        String::from_utf8_lossy(&out.stdout)
            .split_whitespace()
            .next()
            .filter(|h| h.len() == 64 && h.bytes().all(|b| b.is_ascii_hexdigit()))
            .map(|h| h.to_ascii_lowercase())
            .ok_or_else(|| "Nie udało się odczytać sumy SHA-256 pobranego pliku.".into())
    }
}

fn run_install(info: &UpdateInfo, emit: &impl Fn(InstallProgress)) -> Result<(), String> {
    let url = info.asset_url.as_deref().ok_or_else(|| {
        "To wydanie nie zawiera paczki Kadr-Portable-*.exe do auto-aktualizacji.".to_string()
    })?;
    let name = info
        .asset_name
        .as_deref()
        .ok_or_else(|| "Brak nazwy pliku aktualizacji w GitHub Releases.".to_string())?;

    let ver_clean = sanitize_ver(&info.latest);
    let tmp = tempfile::tempdir().map_err(|e| e.to_string())?;
    let tmp_dir = tmp.path();
    let result = (|| -> Result<PathBuf, String> {
        let portable_path = tmp_dir.join(name);
        download_file_with_progress(url, &portable_path, info.asset_size, emit)?;

        emit(InstallProgress::Verifying);
        verify_pe_magic(&portable_path)?;

        let sha_url = info.sha256_url.as_deref().ok_or_else(|| {
            "To wydanie nie zawiera pliku SHA256SUMS.txt — przerwano aktualizację ze względów bezpieczeństwa."
                .to_string()
        })?;
        let sums_path = tmp_dir.join("SHA256SUMS.txt");
        download_file_with_progress(sha_url, &sums_path, 0, &|_| {}).map_err(|_| {
            "Nie udało się pobrać pliku SHA256SUMS.txt — przerwano aktualizację.".to_string()
        })?;
        let sums_txt = std::fs::read_to_string(&sums_path).map_err(|e| {
            format!("Nie udało się odczytać pliku SHA256SUMS.txt ({e}) — przerwano aktualizację.")
        })?;
        let expected = parse_sha256_sum(&sums_txt, name).ok_or_else(|| {
            format!("Plik SHA256SUMS.txt nie zawiera sumy dla {name} — przerwano aktualizację.")
        })?;
        let actual = compute_sha256(&portable_path)?;
        if actual != expected {
            return Err(
                "Suma kontrolna SHA-256 pobranego pliku nie zgadza się — przerwano aktualizację."
                    .into(),
            );
        }
        emit(InstallProgress::Extracting);
        let extract_dir = tmp_dir.join("extracted");
        let mut cmd = std::process::Command::new(&portable_path);
        cmd.arg("--extract-only").arg(&extract_dir);
        hide_window(&mut cmd);
        let status = cmd
            .status()
            .map_err(|e| format!("Nie udało się wypakować nowej wersji ({e})."))?;
        if !status.success() {
            return Err("Rozpakowanie paczki aktualizacji nie powiodło się.".into());
        }

        let staged_exe = extract_dir.join("kadr.exe");
        if !staged_exe.is_file() {
            return Err("Paczka aktualizacji nie zawiera pliku kadr.exe.".into());
        }
        verify_pe_magic(&staged_exe)?;

        emit(InstallProgress::Installing);
        let current_exe = std::env::current_exe()
            .map_err(|e| format!("Nie udało się ustalić ścieżki obecnego programu ({e})."))?;
        replace_exe_atomic(&current_exe, &staged_exe)?;
        update_uninstall_display_version(&ver_clean);
        Ok(current_exe)
    })();

    let _ = std::fs::remove_dir_all(&tmp_dir);
    let exe_path = result?;
    emit(InstallProgress::Done(exe_path));
    Ok(())
}

fn replace_exe_atomic(target_exe: &Path, staged_exe: &Path) -> Result<(), String> {
    let dir = target_exe
        .parent()
        .ok_or_else(|| "Nieprawidłowa ścieżka katalogu aplikacji.".to_string())?;
    let fname = target_exe
        .file_name()
        .ok_or_else(|| "Nieprawidłowa nazwa pliku wykonywalnego.".to_string())?
        .to_string_lossy();
    let new_exe = dir.join(format!("{fname}.new"));
    let old_exe = dir.join(format!("{fname}.old"));

    let _ = std::fs::remove_file(&new_exe);
    let _ = std::fs::remove_file(&old_exe);

    std::fs::copy(staged_exe, &new_exe).map_err(|e| {
        format!("Nie można zapisać nowej wersji w folderze aplikacji (brak uprawnień?): {e}")
    })?;

    if let Err(e) = std::fs::rename(target_exe, &old_exe) {
        let _ = std::fs::remove_file(&new_exe);
        return Err(format!("Nie można podmienić działającego pliku aplikacji: {e}"));
    }

    if let Err(e) = std::fs::rename(&new_exe, target_exe) {
        let _ = std::fs::rename(&old_exe, target_exe);
        let _ = std::fs::remove_file(&new_exe);
        return Err(format!(
            "Błąd finalnej podmiany pliku (przywrócono poprzednią wersję): {e}"
        ));
    }
    Ok(())
}
fn update_uninstall_display_version(version: &str) {
    #[cfg(windows)]
    {
        let mut q = std::process::Command::new("reg.exe");
        q.args(["query", UNINSTALL_REG_KEY]);
        hide_window(&mut q);
        if q.output().is_ok_and(|o| o.status.success()) {
            let mut add = std::process::Command::new("reg.exe");
            add.args([
                "add",
                UNINSTALL_REG_KEY,
                "/v",
                "DisplayVersion",
                "/t",
                "REG_SZ",
                "/d",
                version,
                "/f",
            ]);
            hide_window(&mut add);
            let _ = add.output();
        }
    }
    #[cfg(not(windows))]
    let _ = version;
}

pub fn cleanup_old_exe() {
    if let Ok(exe) = std::env::current_exe() {
        if let (Some(dir), Some(name)) = (exe.parent(), exe.file_name()) {
            let s = name.to_string_lossy();
            let _ = std::fs::remove_file(dir.join(format!("{s}.old")));
            let _ = std::fs::remove_file(dir.join(format!("{s}.new")));
        }
    }
}

pub fn relaunch(exe_path: &Path) -> Result<(), String> {
    std::process::Command::new(exe_path)
        .spawn()
        .map_err(|e| format!("Nie udało się ponownie uruchomić aplikacji ({e})."))?;
    Ok(())
}

pub fn open_release_page(url: &str) {
    let target = if url.starts_with("https://github.com/") {
        url
    } else {
        RELEASES_PAGE_URL
    };
    let prog = if cfg!(windows) {
        "explorer.exe"
    } else {
        "xdg-open"
    };
    let _ = std::process::Command::new(prog).arg(target).spawn();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_compare() {
        assert!(is_newer("1.0.0", "v1.0.1"));
        assert!(is_newer("1.0.0", "1.1.0"));
        assert!(is_newer("1.0.0", "2.0"));
        assert!(!is_newer("1.0.0", "v1.0.0"));
        assert!(!is_newer("1.2.0", "1.1.9"));
    }

    #[test]
    fn pick_assets_and_sha_parsing() {
        let json = serde_json::json!({
            "assets": [
                {
                    "name": "Kadr-Setup-1.0.1.exe",
                    "size": 100,
                    "browser_download_url": "https://github.com/Przemo320/kadr/releases/download/v1.0.1/Kadr-Setup-1.0.1.exe"
                },
                {
                    "name": "Kadr-Portable-1.0.1.exe",
                    "size": 9000,
                    "browser_download_url": "https://github.com/Przemo320/kadr/releases/download/v1.0.1/Kadr-Portable-1.0.1.exe"
                },
                {
                    "name": "SHA256SUMS.txt",
                    "size": 190,
                    "browser_download_url": "https://github.com/Przemo320/kadr/releases/download/v1.0.1/SHA256SUMS.txt"
                }
            ]
        });
        let (name, url, size, sha) = pick_release_assets(&json);
        assert_eq!(name.as_deref(), Some("Kadr-Portable-1.0.1.exe"));
        assert!(url.is_some());
        assert_eq!(size, 9000);
        assert!(sha.is_some());

        let sums = "AABBCCDDEEFF00112233445566778899AABBCCDDEEFF00112233445566778899  Kadr-Portable-1.0.1.exe\n";
        assert_eq!(
            parse_sha256_sum(sums, "Kadr-Portable-1.0.1.exe").as_deref(),
            Some("aabbccddeeff00112233445566778899aabbccddeeff00112233445566778899")
        );

        let certutil_out = "SHA256 hash of file:\r\n4eec 20dc 15ab 3aad 985a 5e19 a836 845e 03ea 9131 052d 4042 e6f1 1425 9be6 bf91\r\nCertUtil: ok\r\n";
        assert_eq!(
            parse_certutil_sha256(certutil_out).as_deref(),
            Some("4eec20dc15ab3aad985a5e19a836845e03ea9131052d4042e6f114259be6bf91")
        );
    }

    #[test]
    fn atomic_replace_swap() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("kadr.exe");
        let staged = dir.path().join("staged.exe");
        std::fs::write(&target, b"OLD_BIN").unwrap();
        std::fs::write(&staged, b"NEW_BIN").unwrap();
        replace_exe_atomic(&target, &staged).unwrap();
        assert_eq!(std::fs::read(&target).unwrap(), b"NEW_BIN");
        assert_eq!(
            std::fs::read(dir.path().join("kadr.exe.old")).unwrap(),
            b"OLD_BIN"
        );
        assert!(!dir.path().join("kadr.exe.new").exists());
    }
}
