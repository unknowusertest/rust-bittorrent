use std::path::Path;

#[cfg(windows)]
const APPLICATION_PROG_ID: &str = r"Applications\rusttorrentclient.exe";
#[cfg(windows)]
const ICON_FILE_NAME: &str = "file-association.ico";
#[cfg(windows)]
const ICON_BYTES: &[u8] = include_bytes!("../icons/file-association.ico");

/// Windows can give a ProgID its own icon without changing the executable,
/// taskbar or shortcut icon. Keep that icon beside the portable runtime data so
/// Explorer can still read it after this process exits.
pub(crate) fn ensure_torrent_file_icon(data_dir: &Path) {
    #[cfg(windows)]
    if let Err(error) = ensure_windows(data_dir) {
        eprintln!("rusttorrentclient: failed to update the .torrent file icon: {error}");
    }
    #[cfg(not(windows))]
    let _ = data_dir;
}

#[cfg(windows)]
fn ensure_windows(data_dir: &Path) -> std::io::Result<()> {
    use winreg::RegKey;
    use winreg::enums::HKEY_CURRENT_USER;

    std::fs::create_dir_all(data_dir)?;
    let icon_path = data_dir.join(ICON_FILE_NAME);
    let icon_file_changed = match std::fs::read(&icon_path) {
        Ok(current) if current == ICON_BYTES => false,
        _ => {
            std::fs::write(&icon_path, ICON_BYTES)?;
            true
        }
    };

    // Quoting handles spaces and commas in the portable folder path; ",0"
    // selects the first icon in the .ico file.
    let icon_location = format!("\"{}\",0", icon_path.display());
    let executable = std::env::current_exe()?;
    let open_command = format!("\"{}\" \"%1\"", executable.display());

    let current_user = RegKey::predef(HKEY_CURRENT_USER);
    let application_path = format!(r"Software\Classes\{APPLICATION_PROG_ID}");
    let (application, _) = current_user.create_subkey(application_path)?;
    let friendly_name_changed =
        set_if_different(&application, "FriendlyAppName", "rusttorrentclient")?;
    let (default_icon, _) = application.create_subkey("DefaultIcon")?;
    let icon_value_changed = set_if_different(&default_icon, "", &icon_location)?;
    let (open_command_key, _) = application.create_subkey(r"shell\open\command")?;
    let command_changed = set_if_different(&open_command_key, "", &open_command)?;

    if icon_file_changed || friendly_name_changed || icon_value_changed || command_changed {
        use windows_sys::Win32::UI::Shell::{SHCNE_ASSOCCHANGED, SHCNF_IDLIST, SHChangeNotify};

        // SAFETY: SHChangeNotify accepts null item pointers for the association
        // notification and this event has no handles for us to release.
        unsafe {
            SHChangeNotify(
                SHCNE_ASSOCCHANGED as i32,
                SHCNF_IDLIST,
                std::ptr::null(),
                std::ptr::null(),
            );
        }
    }
    Ok(())
}

#[cfg(windows)]
fn set_if_different(key: &winreg::RegKey, name: &str, value: &str) -> std::io::Result<bool> {
    let existing: Option<String> = key.get_value(name).ok();
    if existing.as_deref() == Some(value) {
        return Ok(false);
    }
    key.set_value(name, &value)?;
    Ok(true)
}
