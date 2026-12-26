//! A place in the Linux app menu.
use std::path::{Path, PathBuf};

/// The id is the window's app id, so the desktop can tell that they belong together.
fn entry(exe: &Path) -> String {
    let exe = exe.display().to_string().replace('\\', "\\\\\\\\").replace('"', "\\\\\"").replace('`', "\\\\`").replace('$', "\\\\$").replace('%', "%%");
    format!(
        "[Desktop Entry]\nType=Application\nName=Macropad\nComment=Keys and knob of the macropad\nExec=\"{exe}\"\nIcon=ch552-macropad\nTerminal=false\nCategories=Settings;HardwareSettings;\nKeywords=macro;keys;knob;shortcuts;\nStartupWMClass=ch552-macropad\n"
    )
}

/// Written beside its place and then moved there, so a running copy is not disturbed.
fn put(at: &Path, content: &[u8], program: bool) -> Result<(), String> {
    let new = at.with_extension("new");
    let work = || {
        std::fs::create_dir_all(at.parent().unwrap())?;
        std::fs::write(&new, content)?;
        #[cfg(unix)]
        std::fs::set_permissions(&new, std::os::unix::fs::PermissionsExt::from_mode(if program { 0o755 } else { 0o644 }))?;
        std::fs::rename(&new, at)
    };
    let _ = program;
    work().map_err(|e| format!("{}: {e}", at.display()))
}

/// For this user only: a copy of the program, its icon and its place in the app menu.
pub fn install() -> Result<String, String> {
    if !cfg!(target_os = "linux") {
        return Err("Only needed on Linux.".into());
    }
    let var = |n: &str| std::env::var_os(n).filter(|v| !v.is_empty()).map(PathBuf::from);
    let home = var("HOME").ok_or("No home folder.")?;
    let data = var("XDG_DATA_HOME").unwrap_or_else(|| home.join(".local/share"));
    let exe = home.join(".local/bin/ch552-macropad");
    let here = std::env::current_exe().map_err(|e| e.to_string())?;
    if here != exe {
        put(&exe, &std::fs::read(&here).map_err(|e| e.to_string())?, true)?;
    }
    put(&data.join("icons/hicolor/scalable/apps/ch552-macropad.svg"), include_bytes!("../assets/icon.svg"), false)?;
    put(&data.join("applications/ch552-macropad.desktop"), entry(&exe).as_bytes(), false)?;
    // desktops look for new icons only when this folder's date changes
    if let Ok(folder) = std::fs::File::open(data.join("icons/hicolor")) {
        let _ = folder.set_modified(std::time::SystemTime::now());
    }
    Ok(format!("Macropad is in the app menu now. The program is {}", exe.display()))
}
