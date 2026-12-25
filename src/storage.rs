//! The files the plugin writes itself: the key that seals its spawner items, and the switches of
//! `setup` in `config.toml`.

use std::fs;
use std::io::{ErrorKind, Write};
use std::path::Path;

use crate::logic::seal::{KEY_LEN, Key};
use crate::logic::toml_edit;

/// The file of the key, in the plugin's folder.
pub const KEY_FILE: &str = "secret.key";

/// Sets switches of one section of `config.toml`. The server's own saving would drop every
/// comment of the file, warnings included.
pub fn save_flags(folder: &Path, section: &str, flags: &[(&str, bool)]) -> Result<(), String> {
    let failed = |e: std::io::Error| e.to_string();
    let path = folder.join("config.toml");
    let text = fs::read_to_string(&path).map_err(failed)?;
    let changed = toml_edit::set_flags(&text, section, flags)
        .ok_or_else(|| format!("set the values under [{section}] by hand"))?;
    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    replace(&path, changed.as_bytes(), &options).map_err(failed)
}

/// Writes a file beside the old one and, once it is on the disk, puts it in its place.
fn replace(path: &Path, bytes: &[u8], options: &fs::OpenOptions) -> std::io::Result<()> {
    let mut new = path.as_os_str().to_owned();
    new.push(".new");
    let mut file = options.open(&new)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    fs::rename(&new, path)
}

/// Reads the key of this server, or makes one on the first start; `true` when it was made. A
/// file that is there but broken is left alone: a new key would turn every spawner item into
/// an unknown one.
pub fn load_key(folder: &Path) -> Result<(Key, bool), String> {
    let path = folder.join(KEY_FILE);
    match fs::read(&path) {
        Ok(bytes) => Key::new(&bytes)
            .map(|key| (key, false))
            .ok_or_else(|| format!("{KEY_FILE} does not hold {KEY_LEN} bytes; restore it")),
        Err(e) if e.kind() == ErrorKind::NotFound => create(folder, &path).map(|key| (key, true)),
        Err(e) => Err(format!("cannot read {KEY_FILE}: {e}")),
    }
}

fn create(folder: &Path, path: &Path) -> Result<Key, String> {
    let failed = |e: std::io::Error| format!("cannot write {KEY_FILE}: {e}");
    let mut bytes = [0; KEY_LEN];
    getrandom::fill(&mut bytes).map_err(|e| format!("no random numbers: {e}"))?;
    fs::create_dir_all(folder).map_err(failed)?;
    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    replace(path, &bytes, &options).map_err(failed)?;
    Key::new(&bytes).ok_or_else(|| "the new key has the wrong length".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_key_is_made_once_and_kept() {
        let folder = std::env::temp_dir().join(format!("soulsilk-key-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let (first, made) = load_key(&folder).unwrap();
        assert!(made);
        let seal = first.seal(b"data").unwrap();
        let (again, made) = load_key(&folder).unwrap();
        assert!(!made && again.verify(b"data", &seal));
        fs::write(folder.join(KEY_FILE), b"broken").unwrap();
        assert!(load_key(&folder).is_err());
        assert_eq!(fs::read(folder.join(KEY_FILE)).unwrap(), b"broken");
        fs::remove_dir_all(&folder).unwrap();
    }
}
