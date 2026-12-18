// SPDX-License-Identifier: AGPL-3.0-or-later
use super::super::world::CityDetail;
use wgpu::DeviceType;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Platform {
    Desktop,
    Android,
    Fire,
    RedmiPadSe,
}

impl Platform {
    pub(super) fn current() -> Self {
        #[cfg(target_os = "android")]
        {
            static PLATFORM: std::sync::OnceLock<Platform> = std::sync::OnceLock::new();
            *PLATFORM.get_or_init(|| {
                let properties = android_system_properties::AndroidSystemProperties::new();
                Self::android(properties.get("ro.product.model").as_deref())
            })
        }
        #[cfg(not(target_os = "android"))]
        Self::Desktop
    }

    #[cfg(any(test, target_os = "android"))]
    pub(super) fn actor_lod_scale(self) -> f32 {
        // Die im Modell hinterlegte Nahdistanz durch diesen Wert teilen.
        match self {
            Self::RedmiPadSe => 2.,
            Self::Fire => 3.25,
            _ => 2.5,
        }
    }

    #[cfg(any(test, target_os = "android"))]
    fn android(model: Option<&str>) -> Self {
        match model {
            Some("23073RPBFG") => Self::RedmiPadSe,
            Some("KFTRWI") => Self::Fire,
            _ => Self::Android,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Shadows {
    Off,
    Low,
    Medium,
    High,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Reflections {
    Off,
    Quarter,
    Half,
    Full,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Distance {
    M80,
    M160,
    M240,
    M400,
}

/// Ein fehlender Wert folgt auch beim Schnellwechsel dem aktuellen Profil.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Details {
    pub shadows: Option<Shadows>,
    pub reflections: Option<Reflections>,
    pub msaa: Option<bool>,
    pub distance: Option<Distance>,
    pub relief: Option<bool>,
    pub particles: Option<bool>,
    pub models: Option<bool>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Effects {
    pub relief: bool,
    pub particles: bool,
    pub models: bool,
    pub shadow: u32,
    pub contact_shadows: bool,
    /// Teiler der internen Kantenlängen, 0 deaktiviert die Spiegelung.
    pub mirror: u32,
    pub samples: u32,
    pub distance: u32,
}

impl Effects {
    pub fn mirror_size(self, internal: [u32; 2]) -> Option<[u32; 2]> {
        let divisor = std::num::NonZeroU32::new(self.mirror)?;
        Some(internal.map(|n| (n / divisor).max(1)))
    }
}

impl Details {
    pub fn resolve(self, q: Quality) -> Effects {
        self.resolve_for(q, Platform::current())
    }

    fn resolve_for(self, q: Quality, platform: Platform) -> Effects {
        let mut effects = Effects {
            relief: q == Quality::Ultra && self.relief.unwrap_or(true),
            particles: q == Quality::Ultra && self.particles.unwrap_or(true),
            models: q == Quality::Ultra && self.models.unwrap_or(true),
            // Die vorhandenen Kontaktflächen brauchen keinen zweiten Geometriedurchgang.
            contact_shadows: self.shadows != Some(Shadows::Off),
            shadow: match self.shadows {
                None if platform != Platform::Desktop && q == Quality::Tablet => 0,
                None => q.shadow(),
                Some(Shadows::Off) => 0,
                Some(Shadows::Low) => Quality::Tablet.shadow(),
                Some(Shadows::Medium) => Quality::Mittel.shadow(),
                Some(Shadows::High) => Quality::Hoch.shadow(),
            },
            mirror: match self.reflections {
                None => {
                    if q.reflect() {
                        2
                    } else {
                        0
                    }
                }
                Some(Reflections::Off) => 0,
                Some(Reflections::Quarter) => 4,
                Some(Reflections::Half) => 2,
                Some(Reflections::Full) => 1,
            },
            samples: match self.msaa {
                None => q.samples(),
                Some(true) => 4,
                Some(false) => 1,
            },
            distance: match self.distance {
                Some(Distance::M80) => 80,
                Some(Distance::M160) => 160,
                Some(Distance::M240) => 240,
                None | Some(Distance::M400) => 400,
            },
        };
        if platform != Platform::Desktop
            && q == Quality::Tablet
            && self.msaa.is_none()
            && effects.shadow == 0
            && effects.mirror == 0
        {
            effects.samples = 4;
        }
        effects
    }
}

/// Mit VSync lässt sich die ungenutzte GPU-Zeit nicht aus dem Bildabstand ablesen.
/// Daher bis zur nächsten Größenänderung nur absenken, nie hin- und herschalten.
pub struct FrameBudget {
    slow_threshold: f32,
    frames: u32,
    slow: u32,
    levels: std::array::IntoIter<f32, 2>,
}

impl FrameBudget {
    pub fn new(refresh_millihertz: Option<u32>) -> Self {
        let hz = refresh_millihertz
            .filter(|&n| n > 0)
            .unwrap_or(60_000)
            .min(60_000);
        Self {
            slow_threshold: 1.3 * 1000. / hz as f32,
            frames: 0,
            slow: 0,
            levels: [0.85, 0.70].into_iter(),
        }
    }

    pub fn observe(&mut self, elapsed: f32) -> Option<f32> {
        if self.levels.len() == 0 || elapsed > 0.25 {
            return None;
        }
        self.frames += 1;
        self.slow += u32::from(elapsed > self.slow_threshold);
        if self.frames < 90 {
            return None;
        }
        self.frames = 0;
        if std::mem::take(&mut self.slow) >= 23 {
            self.levels.next()
        } else {
            None
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Quality {
    Tablet,
    Mittel,
    Hoch,
    Ultra,
}

impl Quality {
    pub fn automatic(device: DeviceType) -> Self {
        match device {
            DeviceType::IntegratedGpu if cfg!(target_os = "macos") => Self::Hoch,
            DeviceType::DiscreteGpu if !cfg!(target_os = "android") => Self::Hoch,
            DeviceType::IntegratedGpu if !cfg!(target_os = "android") => Self::Mittel,
            _ => Self::Tablet,
        }
    }

    pub fn adaptive_city(self) -> bool {
        self == Self::Tablet
            && matches!(
                self.city_detail(Platform::current()),
                CityDetail::Adaptive | CityDetail::Compact
            )
    }

    pub(super) fn city_detail(self, platform: Platform) -> CityDetail {
        match (self, platform) {
            (_, Platform::RedmiPadSe) => CityDetail::Adaptive,
            (Self::Tablet, Platform::Fire) => CityDetail::Compact,
            (Self::Tablet, _) => CityDetail::Light,
            _ => CityDetail::Full,
        }
    }

    pub fn internal(self, size: [u32; 2]) -> [u32; 2] {
        self.internal_for(size, Platform::current())
    }

    fn internal_for(self, [w, h]: [u32; 2], platform: Platform) -> [u32; 2] {
        let (width, height, limit) = match self {
            Self::Tablet if platform == Platform::Fire => (1024., 640., 0.75f32),
            Self::Tablet if platform == Platform::RedmiPadSe => (1088., 680., 0.75f32),
            Self::Tablet if platform == Platform::Android => (1280., 800., 0.75f32),
            Self::Tablet => (960., 540., 0.75f32),
            Self::Mittel => (1600., 900., 0.88),
            Self::Ultra => return [w.max(1), h.max(1)],
            Self::Hoch if cfg!(target_os = "macos") => return [w.max(1), h.max(1)],
            Self::Hoch => (1920., 1080., 1.),
        };
        let scale = limit.min(width / w as f32).min(height / h as f32);
        [w, h].map(|n| ((n as f32 * scale).round() as u32).max(1))
    }

    pub fn samples(self) -> u32 {
        if matches!(self, Self::Hoch | Self::Ultra) {
            4
        } else {
            1
        }
    }
    pub fn shadow(self) -> u32 {
        match self {
            Self::Ultra => 3072,
            Self::Hoch => 2048,
            Self::Mittel => 1280,
            Self::Tablet => 768,
        }
    }
    pub fn reflect(self) -> bool {
        matches!(self, Self::Hoch | Self::Ultra)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(target_os = "macos")]
    #[test]
    fn unified_memory_gpu_uses_retina_pixels() {
        let q = Quality::automatic(DeviceType::IntegratedGpu);
        assert_eq!(q, Quality::Hoch);
        assert_eq!(q.internal([3456, 2234]), [3456, 2234]);
        assert_eq!(q.internal([0, 0]), [1, 1]);
        assert_eq!(Quality::Mittel.internal([2560, 1440]), [1600, 900]);
    }

    #[test]
    fn redmi_uses_adaptive_city_with_tablet_effects() {
        let redmi = Platform::android(Some("23073RPBFG"));
        assert_eq!(redmi, Platform::RedmiPadSe);
        let tablet = Quality::Tablet;
        assert_eq!(redmi.actor_lod_scale(), 2.);
        assert_eq!(Platform::Fire.actor_lod_scale(), 3.25);
        assert_eq!(tablet.city_detail(redmi), CityDetail::Adaptive);
        assert_eq!(tablet.city_detail(Platform::Fire), CityDetail::Compact);
        assert_eq!(tablet.city_detail(Platform::Android), CityDetail::Light);
        assert_eq!(tablet.internal_for([1920, 1200], redmi), [1088, 680]);
        let d = Details::default();
        assert_eq!(
            d.resolve_for(tablet, redmi),
            d.resolve_for(tablet, Platform::Android)
        );
        for q in [Quality::Mittel, Quality::Hoch] {
            assert_eq!(q.city_detail(redmi), CityDetail::Adaptive);
            assert_eq!(
                q.internal_for([1920, 1200], redmi),
                q.internal_for([1920, 1200], Platform::Android)
            );
        }
    }

    #[test]
    fn fire_reduces_world_pixels_only_in_tablet_profile() {
        let fire = Platform::android(Some("KFTRWI"));
        assert_eq!(fire, Platform::Fire);
        assert_eq!(Platform::android(None), Platform::Android);
        assert_eq!(Platform::android(Some("unknown")), Platform::Android);
        let size = [1920, 1200];
        let tablet = Quality::Tablet;
        assert_eq!(tablet.internal_for(size, fire), [1024, 640]);
        let mut details = Details::default();
        assert_eq!(details.resolve_for(tablet, fire).samples, 4);
        details.msaa = Some(false);
        assert_eq!(details.resolve_for(tablet, fire).samples, 1);
        for q in [Quality::Mittel, Quality::Hoch] {
            assert_eq!(
                q.internal_for(size, fire),
                q.internal_for(size, Platform::Android)
            );
        }
    }

    #[test]
    fn android_tablet_smooths_edges_and_respects_manual_effects() {
        let tablet = Quality::Tablet;
        assert_eq!(
            tablet.internal_for([1920, 1200], Platform::Android),
            [1280, 800]
        );
        assert_eq!(
            tablet.internal_for([1920, 1200], Platform::Desktop),
            [864, 540]
        );
        assert_eq!(
            tablet.internal_for([1920, 1080], Platform::Android),
            [1280, 720]
        );
        assert_eq!(
            tablet.internal_for([1280, 720], Platform::Android),
            [960, 540]
        );
        let mut d = Details::default();
        let resolve = |d: Details| d.resolve_for(tablet, Platform::Android);
        assert_eq!(resolve(d).samples, 4);
        assert_eq!(d.resolve_for(tablet, Platform::Desktop).samples, 1);
        d.shadows = Some(Shadows::Off);
        assert_eq!(resolve(d).samples, 4);
        d.msaa = Some(false);
        assert_eq!(resolve(d).samples, 1);
        d.msaa = None;
        d.shadows = Some(Shadows::Low);
        assert_eq!(resolve(d).samples, 1);
        d.shadows = None;
        d.reflections = Some(Reflections::Quarter);
        assert_eq!(resolve(d).samples, 1);
        d.msaa = Some(true);
        assert_eq!(resolve(d).samples, 4);
    }

    #[test]
    fn android_tablet_defaults_to_contacts_and_respects_shadow_overrides() {
        let mut d = Details::default();
        let contacts = d.resolve_for(Quality::Tablet, Platform::Android);
        assert!(contacts.contact_shadows);
        assert_eq!(contacts.shadow, 0);
        assert_eq!(
            d.resolve_for(Quality::Tablet, Platform::Desktop).shadow,
            768
        );
        for q in [Quality::Mittel, Quality::Hoch] {
            assert_eq!(
                d.resolve_for(q, Platform::Android),
                d.resolve_for(q, Platform::Desktop)
            );
        }
        d.shadows = Some(Shadows::Off);
        assert!(
            !d.resolve_for(Quality::Tablet, Platform::Android)
                .contact_shadows
        );
        d.shadows = Some(Shadows::Low);
        assert_eq!(
            d.resolve_for(Quality::Tablet, Platform::Android).shadow,
            768
        );
    }

    #[test]
    fn overrides_affect_only_the_selected_options_in_every_profile() {
        let mut d = Details::default();
        for q in [Quality::Tablet, Quality::Mittel, Quality::Hoch] {
            let fx = d.resolve_for(q, Platform::Desktop);
            assert_eq!(fx.samples, q.samples());
            assert_eq!(fx.shadow, q.shadow());
            assert_eq!(fx.mirror > 0, q.reflect());
            assert_eq!(fx.distance, 400);
        }
        d.shadows = Some(Shadows::High);
        d.distance = Some(Distance::M80);
        let tablet = d.resolve(Quality::Tablet);
        assert_eq!(
            (
                tablet.samples,
                tablet.shadow,
                tablet.mirror,
                tablet.distance
            ),
            (1, 2048, 0, 80)
        );
        d.msaa = Some(false);
        d.reflections = Some(Reflections::Quarter);
        d.shadows = None;
        let medium = d.resolve(Quality::Mittel);
        assert_eq!(
            (
                medium.samples,
                medium.shadow,
                medium.mirror,
                medium.distance
            ),
            (1, 1280, 4, 80)
        );
        assert_eq!(d.resolve(Quality::Hoch).samples, 1);
    }
    #[test]
    fn normal_vsync_or_rare_stalls_keep_the_initial_resolution() {
        for hz in [30, 50, 60, 120] {
            let mut budget = FrameBudget::new(Some(hz * 1000));
            for frame in 0..360 {
                let seconds = if frame % 12 == 0 {
                    0.075
                } else {
                    1. / hz as f32
                };
                assert_eq!(budget.observe(seconds), None, "{hz} Hz");
            }
        }
    }

    #[test]
    fn sustained_frame_drops_reduce_detail_in_two_bounded_steps() {
        let mut budget = FrameBudget::new(None);
        for _ in 0..89 {
            assert_eq!(budget.observe(0.033), None);
        }
        assert_eq!(budget.observe(0.033), Some(0.85));
        for _ in 0..90 {
            assert_eq!(budget.observe(0.0167), None);
        }
        let changes: Vec<_> = (0..400).filter_map(|_| budget.observe(0.031)).collect();
        assert_eq!(changes, vec![0.7]);
    }

    #[test]
    fn slow_hardware_uses_bounded_geometry_and_raster_budgets() {
        let q = Quality::automatic(wgpu::DeviceType::Cpu);
        assert_eq!(q, Quality::Tablet);
        assert_eq!(q.internal_for([2560, 1600], Platform::Desktop), [864, 540]);
        assert_eq!(q.samples(), 1);
        assert!(!q.reflect());
        assert!(q.shadow() <= 1024);
        for size in [[1, 1], [1280, 720], [1080, 1920]] {
            let [w, h] = q.internal_for(size, Platform::Desktop);
            assert!(w > 0 && h > 0 && w <= 960 && h <= 540);
        }
    }
    #[test]
    fn full_and_light_scenes_keep_the_route_and_stops() {
        let r = oeffi_arcade::route::Route::vienna();
        let light = crate::world::city_light(&r);
        let full = crate::world::city(&r);
        assert!(light.vertices.len() * 2 < full.vertices.len());
        let essential = |m: &oeffi_arcade::mesh::Mesh| {
            m.vertices
                .iter()
                .filter(|v| {
                    matches!(v.color >> 24, 2 | 16)
                        || matches!(v.color, 0x090b458c | 0x09ce092a | 0x01bdbebf)
                        || v.color == 0x01ffb324
                })
                .map(|v| v.position)
                .collect::<Vec<_>>()
        };
        let road = essential(&light);
        assert!(road.len() > r.road.len() * 3);
        assert_eq!(essential(&full), road);
    }
}

/// 90 Bilder zum Absenken, mehrere stabile Fenster zur Erholung. Bei
/// VSync messen wir die Renderzeit stichprobenartig ohne Warten aufs Fenster.
#[cfg(target_os = "macos")]
#[derive(Default)]
pub struct MetalBudget {
    level: u8,
    frames: u16,
    late: u16,
    stable: u16,
    reserve: bool,
    cooldown: u16,
    elapsed: f32,
    retries: [u16; 6],
    uneven: u8,
}
#[cfg(target_os = "macos")]
impl MetalBudget {
    // Bei 120 Hz kostet ein verpasstes Intervall bereits 16,67 ms.
    pub fn ultra(&mut self, seconds: f32) -> Option<u8> {
        if !(0.0..0.25).contains(&seconds) {
            return None;
        }
        self.frames += 1;
        self.elapsed += seconds;
        self.late += u16::from(seconds >= 0.0155);
        // Einzelne verpasste Displayintervalle und das Anlegen neuer Renderziele
        // sollen keine Kaskade weiterer Auflösungswechsel auslösen.
        if self.frames < 60 && !(self.frames >= 15 && self.elapsed > self.frames as f32 / 60.) {
            return None;
        }
        let mean = std::mem::take(&mut self.elapsed) / f32::from(std::mem::take(&mut self.frames));
        let late = std::mem::take(&mut self.late);
        let before = self.level;
        // Bei guter mittlerer Bildrate zuerst nur Reflexionen und eine
        // moderate Skalierung einsetzen. Die Notstufen sind für echte Last.
        // Bei längeren Lastspitzen im Cockpit kann der Schnitt noch über
        // 100 fps liegen. Erst nach vier auffälligen Fenstern weiter absenken.
        self.uneven = if late >= 3 {
            self.uneven.saturating_add(1)
        } else {
            0
        };
        let limit = if mean > 1. / 75. {
            5
        } else if self.uneven >= 4 {
            4
        } else if late >= 16 || mean > 1. / 95. {
            // Ein gutes Mittel kann lange Folgen abwechselnd kurzer und
            // langer Bilder verdecken. Eine weitere Stufe behält alle Effekte.
            3
        } else {
            2
        };
        if mean > 1. / 75. || late >= 3 {
            if self.level < limit {
                self.uneven = 0;
                self.level += 1;
                // Pro Stufe länger warten, wenn ein Versuch mit mehr Details
                // gleich wieder zur Absenkung geführt hat.
                let wait = &mut self.retries[self.level as usize];
                *wait = match *wait {
                    0 => 8,
                    8 => 24,
                    n => (n * 10).min(480),
                };
            }
            self.stable = 0;
        } else if late <= 1 && mean < 0.0105 && self.level > 0 {
            self.stable += 1;
            if self.stable >= self.retries[self.level as usize] {
                self.level -= 1;
                self.stable = 0;
            }
        } else {
            self.stable = 0;
        }
        (before != self.level).then_some(self.level)
    }

    pub fn sample_due(&self) -> bool {
        self.level > 0 && self.frames == 89
    }
    pub fn sample(&mut self, seconds: f32) {
        self.reserve = seconds < 0.011;
    }
    pub fn observe(&mut self, seconds: f32) -> Option<u8> {
        if seconds > 0.25 {
            return None;
        }
        self.frames += 1;
        self.late += u16::from(seconds > 0.020);
        if self.frames < 90 {
            return None;
        }
        self.frames = 0;
        let late = std::mem::take(&mut self.late);
        let reserve = std::mem::take(&mut self.reserve);
        let before = self.level;
        if late >= 5 {
            self.level = (self.level + 1).min(4);
            self.stable = 0;
            self.cooldown = (self.cooldown + 2).min(16);
        } else if late <= 1 && reserve && self.level > 0 {
            self.stable += 1;
            if self.stable >= self.cooldown.max(5) {
                self.level -= 1;
                self.stable = 0;
            }
        } else {
            self.stable = 0;
        }
        (before != self.level).then_some(self.level)
    }
}

#[cfg(all(test, target_os = "macos"))]
#[test]
fn metal_recovers_only_with_sustained_headroom() {
    let mut budget = MetalBudget::default();
    let mut window = |slow, render| {
        budget.sample(render);
        (0..90)
            .filter_map(|i| budget.observe(if i < slow { 0.033 } else { 0.0167 }))
            .collect::<Vec<_>>()
    };
    assert!(window(1, 0.008).is_empty());
    assert_eq!(window(7, 0.019), [1]);
    assert_eq!(window(90, 0.018), [2]);
    for _ in 0..8 {
        assert!(window(0, 0.015).is_empty());
    }
    for _ in 0..4 {
        assert!(window(0, 0.009).is_empty());
    }
    assert_eq!(window(0, 0.009), [1]);
    assert!(window(1, 0.009).is_empty());
}

#[cfg(all(test, target_os = "macos"))]
#[test]
fn ultra_respects_disabled_effects_and_recovers_after_55_fps() {
    let manual = Details {
        particles: Some(false),
        relief: Some(true),
        ..Default::default()
    };
    let mut b = MetalBudget::default();
    assert_eq!(b.ultra(0.03), None);
    for _ in 0..30 {
        assert_eq!(b.ultra(0.008), None);
    }
    assert_eq!(
        (0..150)
            .filter_map(|_| b.ultra(1. / 55.))
            .collect::<Vec<_>>(),
        [1, 2, 3, 4, 5]
    );
    assert_eq!(
        (0..3200).filter_map(|_| b.ultra(0.008)).collect::<Vec<_>>(),
        [4, 3, 2, 1, 0]
    );
    let fx = manual.resolve(Quality::Ultra);
    assert!(!fx.particles && fx.relief && fx.models);
    assert!(!manual.resolve(Quality::Hoch).relief);
}

#[cfg(all(test, target_os = "macos"))]
#[test]
fn ultra_avoids_cascading_resizes_on_display_jitter() {
    let mut budget = MetalBudget::default();
    let changes = (0..300)
        .filter_map(|i| budget.ultra(if i % 5 == 0 { 1. / 60. } else { 1. / 120. }))
        .collect::<Vec<_>>();
    assert_eq!(changes, [1, 2]);
}

#[cfg(all(test, target_os = "macos"))]
#[test]
fn ultra_backs_off_after_a_failed_return_to_native_resolution() {
    let mut budget = MetalBudget::default();
    let mut feed = |n, dt| (0..n).filter_map(|_| budget.ultra(dt)).collect::<Vec<_>>();
    assert_eq!(feed(60, 0.016), [1]);
    assert_eq!(feed(480, 0.008), [0]);
    assert_eq!(feed(60, 0.016), [1]);
    assert!(feed(480, 0.008).is_empty());
    assert_eq!(feed(960, 0.008), [0]);
}

#[cfg(all(test, target_os = "macos"))]
#[test]
fn ultra_preserves_effects_during_brief_uneven_pacing() {
    let mut budget = MetalBudget::default();
    let changes = (0..300)
        .filter_map(|i| budget.ultra(if i % 2 == 0 { 1. / 120. } else { 1. / 60. }))
        .collect::<Vec<_>>();
    assert_eq!(changes, [1, 2, 3]);
}

#[cfg(all(test, target_os = "macos"))]
#[test]
fn ultra_responds_to_persistent_misses_even_above_100_fps() {
    let mut budget = MetalBudget::default();
    let changes = (0..900)
        .filter_map(|i| budget.ultra(if i % 10 == 0 { 1. / 60. } else { 1. / 120. }))
        .collect::<Vec<_>>();
    assert_eq!(changes, [1, 2, 3, 4]);
}
