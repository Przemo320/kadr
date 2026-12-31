use crate::project::{err, Res};
use std::path::{Path, PathBuf};
pub enum Pick<'a> {
    Json,
    Images,
    One,
    Open,
    Save(&'a str),
    Folder,
}
#[cfg(windows)]
pub fn pick(kind: Pick<'_>) -> Res<Vec<PathBuf>> {
    let dlg = rfd::FileDialog::new();
    let result = match kind {
        Pick::Images | Pick::One => {
            let dlg = dlg.add_filter("Obrazy", &["png", "jpg", "jpeg", "webp", "bmp", "ico"]);
            if matches!(kind, Pick::Images) {
                return Ok(dlg
                    .set_title("Dodaj zrzuty ekranu")
                    .pick_files()
                    .unwrap_or_default());
            }
            dlg.set_title("Wybierz obraz").pick_file()
        }
        Pick::Json => dlg.add_filter("JSON", &["json"]).pick_file(),
        Pick::Open => dlg.add_filter("Projekt Kadr", &["kadr"]).pick_file(),
        Pick::Save(name) => dlg
            .add_filter("Projekt Kadr", &["kadr"])
            .set_file_name(name)
            .save_file(),
        Pick::Folder => dlg
            .set_title("Gdzie utworzyć folder z grafikami?")
            .pick_folder(),
    };
    Ok(result.into_iter().collect())
}
#[cfg(not(windows))]
pub fn pick(kind: Pick<'_>) -> Res<Vec<PathBuf>> {
    let mut cmd = std::process::Command::new("zenity");
    cmd.arg("--file-selection");
    match kind {
        Pick::Images => {
            cmd.args(["--multiple", "--separator=\n"]);
        }
        Pick::One => {}
        Pick::Json => {
            cmd.arg("--file-filter=*.json");
        }
        Pick::Open => {
            cmd.arg("--file-filter=*.kadr");
        }
        Pick::Save(name) => {
            cmd.args(["--save", "--confirm-overwrite"])
                .arg(format!("--filename={name}"));
        }
        Pick::Folder => {
            cmd.arg("--directory");
        }
    }
    let out = cmd
        .output()
        .map_err(|e| format!("Potrzebny jest program zenity ({e})"))?;
    if !out.status.success() {
        return Ok(vec![]);
    }
    Ok(String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(PathBuf::from)
        .collect())
}
pub fn folder(path: &Path) -> Res<()> {
    let cmd = if cfg!(windows) {
        "explorer.exe"
    } else {
        "xdg-open"
    };
    std::process::Command::new(cmd)
        .arg(path)
        .spawn()
        .map_err(err)?;
    Ok(())
}
