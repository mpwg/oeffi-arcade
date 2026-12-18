// SPDX-License-Identifier: AGPL-3.0-or-later
//! Ein ausgewähltes Paket bleibt für die gesamte Fahrt unverändert.
use anyhow::{Context, Result, ensure};
use serde::de::DeserializeOwned;
use std::{
    path::{Component, Path},
    sync::OnceLock,
};

#[cfg(not(target_os = "android"))]
use std::path::PathBuf;
#[cfg(target_os = "android")]
use winit::platform::android::activity::ndk::asset::AssetManager;

// Der Manager gehört zur Application und bleibt über einen Wechsel der Activity gültig.
#[cfg(target_os = "android")]
static APK: OnceLock<AssetManager> = OnceLock::new();

#[cfg(all(target_os = "android", not(test)))]
pub(crate) fn init_android(manager: AssetManager) {
    APK.get_or_init(|| manager);
}

#[cfg(target_os = "android")]
pub fn root() -> &'static Path {
    Path::new("assets")
}

#[cfg(not(target_os = "android"))]
pub fn root() -> &'static Path {
    static ROOT: OnceLock<PathBuf> = OnceLock::new();
    ROOT.get_or_init(|| {
        if let Some(value) = std::env::var_os("OEFFI_ASSETS") {
            return PathBuf::from(value);
        }
        if let Ok(exe) = std::env::current_exe()
            && let Some(dir) = exe.parent()
        {
            let adjacent = dir.join("assets");
            if adjacent.exists() {
                return adjacent;
            }
            #[cfg(target_os = "macos")]
            if let Some(path) = app_assets(dir) {
                return path;
            }
        }
        Path::new(env!("CARGO_MANIFEST_DIR")).join("assets")
    })
}

#[cfg(target_os = "macos")]
fn app_assets(dir: &Path) -> Option<PathBuf> {
    let contents = dir.parent()?;
    dir.ends_with("Contents/MacOS")
        .then(|| contents.join("Resources/assets"))
}

pub fn read(path: &str) -> Result<Vec<u8>> {
    ensure!(
        !path.is_empty()
            && Path::new(path)
                .components()
                .all(|c| matches!(c, Component::Normal(_))),
        "Ungültiger Paketpfad „{path}“"
    );
    read_file(path)
}

#[cfg(target_os = "android")]
fn read_file(path: &str) -> Result<Vec<u8>> {
    use std::{ffi::CString, io::Read};
    let mut file = APK
        .get()
        .context("Android-Paket fehlt")?
        .open(&CString::new(path)?)
        .with_context(|| format!("Datei „assets/{path}“ fehlt im APK"))?;
    let mut data = Vec::with_capacity(file.length());
    file.read_to_end(&mut data)
        .with_context(|| format!("Datei „assets/{path}“ konnte nicht geladen werden"))?;
    Ok(data)
}

#[cfg(not(target_os = "android"))]
fn read_file(path: &str) -> Result<Vec<u8>> {
    let full = root().join(path);
    std::fs::read(&full)
        .with_context(|| format!("Datei „{}“ konnte nicht geladen werden", full.display()))
}

pub fn load_json<T: DeserializeOwned>(path: &str) -> Result<T> {
    serde_json::from_slice(&read(path)?)
        .with_context(|| format!("Ungültige Daten in „{}“", root().join(path).display()))
}

pub fn validate() -> Result<()> {
    #[derive(serde::Deserialize)]
    struct Package {
        format: u32,
    }
    let package: Package = load_json("paket.json")?;
    ensure!(
        package.format == 2,
        "Unpassendes Format {} in „{}“. Öffi Arcade benötigt das vollständige Modellpaket im Format 2.",
        package.format,
        root().join("paket.json").display()
    );
    Ok(())
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;

    #[test]
    fn bundled_assets_resolve_without_the_source_tree() {
        let contents = Path::new("/Programme/Öffi Arcade.app/Contents");
        assert_eq!(
            app_assets(&contents.join("MacOS")),
            Some(contents.join("Resources/assets"))
        );
        assert_eq!(app_assets(Path::new("/tmp/target/release")), None);
        assert_eq!(app_assets(Path::new("/tmp/MacOS")), None);
    }
}
