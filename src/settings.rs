// SPDX-License-Identifier: AGPL-3.0-or-later
use super::render::Quality;
use anyhow::Context;
use std::{
    fs,
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    pub steering_assist: bool,
    pub brake_assist: bool,
    pub bus: oeffi_arcade::drive::BusType,
    pub quality: Option<Quality>,
    pub dlss: bool,
    pub scale: Scale,
    pub fps: bool,
    pub details: super::render::Details,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Scale {
    #[default]
    Auto,
    Full,
    Balanced,
    Fast,
}

impl Scale {
    pub fn factor(self) -> f32 {
        match self {
            Self::Auto | Self::Full => 1.,
            Self::Balanced => 0.85,
            Self::Fast => 0.7,
        }
    }
}

#[cfg(target_os = "android")]
static DATA: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

#[cfg(target_os = "android")]
pub fn init_android(directory: Option<PathBuf>) {
    if let Some(dir) = directory {
        DATA.get_or_init(|| dir);
    }
}

#[cfg(target_os = "android")]
fn path() -> Option<PathBuf> {
    Some(DATA.get()?.join("grafik.json"))
}

#[cfg(any(not(target_os = "android"), test))]
fn config_path(xdg: Option<PathBuf>, home: Option<PathBuf>) -> Option<PathBuf> {
    let base = xdg
        .filter(|p| p.is_absolute())
        .or_else(|| home.filter(|p| p.is_absolute()).map(|p| p.join(".config")))?;
    Some(base.join("oeffi-arcade/grafik.json"))
}

#[cfg(not(target_os = "android"))]
fn path() -> Option<PathBuf> {
    use std::env;
    config_path(
        env::var_os("XDG_CONFIG_HOME").map(PathBuf::from),
        env::var_os("HOME").map(PathBuf::from),
    )
}

impl Settings {
    pub fn load() -> Self {
        path().as_deref().map(Self::load_from).unwrap_or_default()
    }

    fn read(path: &Path) -> serde_json::Result<Self> {
        let data = fs::read(path).map_err(serde_json::Error::io)?;
        serde_json::from_slice(&data)
    }

    fn load_from(path: &Path) -> Self {
        Self::read(path).unwrap_or_else(|error| {
            if error.io_error_kind() != Some(ErrorKind::NotFound) {
                eprintln!(
                    "Grafikeinstellungen aus „{}“ werden ignoriert: {error}",
                    path.display()
                );
            }
            Self::default()
        })
    }

    pub fn save(self) -> anyhow::Result<()> {
        let path = path().context("Kein Konfigurationsverzeichnis gefunden")?;
        self.save_to(&path)
            .with_context(|| format!("Grafikeinstellungen in „{}“ speichern", path.display()))
    }

    fn save_to(self, path: &Path) -> anyhow::Result<()> {
        match Self::read(path) {
            Ok(saved) if saved == self => return Ok(()),
            Err(error) if error.is_io() && error.io_error_kind() != Some(ErrorKind::NotFound) => {
                return Err(error.into());
            }
            _ => {}
        }
        fs::create_dir_all(path.parent().context("Konfigurationsverzeichnis fehlt")?)?;
        let bytes = serde_json::to_vec_pretty(&self)?;
        let temp = path.with_extension(format!("{}.tmp", std::process::id()));
        let mut file = fs::File::create_new(&temp)?;
        if let Err(error) = file.write_all(&bytes).and_then(|_| fs::rename(&temp, path)) {
            let _ = fs::remove_file(&temp);
            return Err(error.into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn older_files_keep_profile_defaults_and_individual_options_survive_reloading() {
        use crate::render::{Details, Distance, Reflections, Shadows};
        let mut s: Settings =
            serde_json::from_str(r#"{"quality":"Hoch","scale":"Fast","fps":true}"#).unwrap();
        assert_eq!(s.details, Details::default());
        s.details = Details {
            shadows: Some(Shadows::Off),
            reflections: Some(Reflections::Quarter),
            msaa: Some(true),
            distance: Some(Distance::M160),
            ..Default::default()
        };
        let encoded = serde_json::to_string(&s).unwrap();
        assert_eq!(serde_json::from_str::<Settings>(&encoded).unwrap(), s);
        assert!(serde_json::from_str::<Settings>(r#"{"details":{"distance":0}}"#).is_err());
    }

    #[test]
    fn scales_set_the_initial_resolution() {
        assert_eq!(Settings::default().scale.factor(), 1.);
        assert_eq!(Scale::Full.factor(), 1.);
        assert_eq!(Scale::Balanced.factor(), 0.85);
        assert_eq!(Scale::Fast.factor(), 0.7);
    }

    #[test]
    fn absolute_xdg_path_takes_precedence_over_home() {
        let home = std::env::temp_dir();
        let xdg = home.join("Einstellungen");
        assert_eq!(
            config_path(Some(xdg.clone()), Some(home.clone())).unwrap(),
            xdg.join("oeffi-arcade/grafik.json")
        );
        for invalid in [None, Some(PathBuf::new()), Some("relativ".into())] {
            assert_eq!(
                config_path(invalid, Some(home.clone())).unwrap(),
                home.join(".config/oeffi-arcade/grafik.json")
            );
        }
        assert!(config_path(None, None).is_none());
    }

    #[test]
    fn only_a_change_replaces_the_settings_file() -> anyhow::Result<()> {
        let dir = std::env::temp_dir().join(format!("oeffi-grafik-{}", std::process::id()));
        fs::create_dir(&dir)?;
        let path = dir.join("oeffi-arcade/grafik.json");
        assert_eq!(Settings::load_from(&path), Settings::default());
        assert!(!path.exists());
        let settings = Settings {
            steering_assist: true,
            brake_assist: true,
            bus: oeffi_arcade::drive::BusType::Solo,
            quality: Some(Quality::Mittel),
            dlss: true,
            scale: Scale::Balanced,
            fps: true,
            ..Default::default()
        };
        settings.save_to(&path)?;
        assert_eq!(Settings::load_from(&path), settings);

        let original = dir.join("original.json");
        fs::hard_link(&path, &original)?;
        let formatted = format!("{}\n", fs::read_to_string(&path)?);
        fs::write(&path, &formatted)?;
        settings.save_to(&path)?;
        assert_eq!(fs::read_to_string(&path)?, formatted);
        Settings::default().save_to(&path)?;
        assert_eq!(Settings::load_from(&path), Settings::default());
        assert_eq!(fs::read_to_string(&original)?, formatted);

        fs::write(&path, b"{")?;
        assert_eq!(Settings::load_from(&path), Settings::default());
        assert_eq!(fs::read(&path)?, b"{");
        fs::remove_dir_all(&dir)?;
        Ok(())
    }
}
