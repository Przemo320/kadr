use crate::project::*;
use std::process::Command;

fn run(args: &[&str]) -> Res<Vec<u8>> {
    let mut c = Command::new("adb");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x08000000);
    }
    let r = c
        .args(args)
        .output()
        .map_err(|e| format!("ADB — sprawdź Android Platform Tools i PATH. {e}"))?;
    if !r.status.success() {
        return Err(String::from_utf8_lossy(&r.stderr).into_owned());
    }
    Ok(r.stdout)
}
fn demo(args: &[&str]) -> Res<()> {
    let mut v = vec![
        "shell",
        "am",
        "broadcast",
        "-a",
        "com.android.systemui.demo",
        "-e",
        "command",
    ];
    v.extend_from_slice(args);
    run(&v).map(|_| ())
}
pub fn capture() -> Res<Vec<u8>> {
    let old = run(&["shell", "settings", "get", "global", "sysui_demo_allowed"])?;
    let old = String::from_utf8_lossy(&old);
    let old = old.trim();
    if !matches!(old, "null" | "0" | "1") {
        return Err("Nieznany stan trybu demo".into());
    }
    if run(&["shell", "settings", "get", "global", "sysui_tuner_demo_on"])?.starts_with(b"1") {
        return Err("Wyłącz wcześniej uruchomiony tryb demo.".into());
    }
    run(&[
        "shell",
        "settings",
        "put",
        "global",
        "sysui_demo_allowed",
        "1",
    ])?;
    let result = (|| {
        demo(&["enter"])?;
        demo(&["clock", "-e", "hhmm", "1200"])?;
        demo(&["battery", "-e", "level", "100", "-e", "plugged", "false"])?;
        demo(&[
            "network", "-e", "wifi", "show", "-e", "level", "4", "-e", "fully", "true",
        ])?;
        demo(&["notifications", "-e", "visible", "false"])?;
        std::thread::sleep(std::time::Duration::from_millis(650));
        run(&["exec-out", "screencap", "-p"])
    })();
    let exit = demo(&["exit"]);
    let restore = if old == "null" {
        run(&[
            "shell",
            "settings",
            "delete",
            "global",
            "sysui_demo_allowed",
        ])
    } else {
        run(&[
            "shell",
            "settings",
            "put",
            "global",
            "sysui_demo_allowed",
            old,
        ])
    };
    if exit.is_err() || restore.is_err() {
        return Err("Nie udało się przywrócić ustawień demo. Sprawdź urządzenie.".into());
    }
    result
}
