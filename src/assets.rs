// SPDX-License-Identifier: AGPL-3.0-or-later
//! Ein ausgewähltes Paket bleibt für die gesamte Fahrt unverändert.
use anyhow::{Context, Result, ensure};
use serde::de::DeserializeOwned;
use std::{
    path::{Component, Path, PathBuf},
    sync::OnceLock,
};

pub fn root() -> &'static Path {
    static ROOT: OnceLock<PathBuf> = OnceLock::new();
    ROOT.get_or_init(|| {
        if let Some(value) = std::env::var_os("OEFFI_ASSETS") {
            return PathBuf::from(value);
        }
        let adjacent = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.join("assets")));
        if let Some(p) = adjacent.filter(|p| p.exists()) {
            return p;
        }
        Path::new(env!("CARGO_MANIFEST_DIR")).join("assets")
    })
}

pub fn read(path: &str) -> Result<Vec<u8>> {
    ensure!(
        !path.is_empty()
            && Path::new(path)
                .components()
                .all(|c| matches!(c, Component::Normal(_))),
        "Ungültiger Paketpfad „{path}“"
    );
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
