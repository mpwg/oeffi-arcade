use wgpu::DeviceType;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Quality {
    Tablet,
    Mittel,
    Hoch,
}

impl Quality {
    pub fn automatic(device: DeviceType) -> Self {
        match device {
            DeviceType::DiscreteGpu if !cfg!(target_os = "android") => Self::Hoch,
            DeviceType::IntegratedGpu if !cfg!(target_os = "android") => Self::Mittel,
            _ => Self::Tablet,
        }
    }

    pub fn internal(self, [w, h]: [u32; 2]) -> [u32; 2] {
        let (width, height, limit) = match self {
            Self::Tablet => (960., 540., 0.75f32),
            Self::Mittel => (1600., 900., 0.88),
            Self::Hoch => (1920., 1080., 1.),
        };
        let scale = limit.min(width / w as f32).min(height / h as f32);
        [w, h].map(|n| ((n as f32 * scale).round() as u32).max(1))
    }

    pub fn samples(self) -> u32 {
        if self == Self::Hoch { 4 } else { 1 }
    }
    pub fn shadow(self) -> u32 {
        match self {
            Self::Hoch => 2048,
            Self::Mittel => 1280,
            Self::Tablet => 768,
        }
    }
    pub fn reflect(self) -> bool {
        self == Self::Hoch
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slow_hardware_uses_bounded_geometry_and_raster_budgets() {
        let q = Quality::automatic(wgpu::DeviceType::Cpu);
        assert_eq!(q, Quality::Tablet);
        assert_eq!(q.internal([2560, 1600]), [864, 540]);
        assert_eq!(q.samples(), 1);
        assert!(!q.reflect());
        assert!(q.shadow() <= 1024);
        for size in [[1, 1], [1280, 720], [1080, 1920]] {
            let [w, h] = q.internal(size);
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
                .filter(|v| v.color == 0x02747477 || v.color == 0x01c6001d || v.color == 0x01ffb324)
                .map(|v| v.position)
                .collect::<Vec<_>>()
        };
        let road = essential(&light);
        assert!(road.len() > r.road.len() * 3);
        assert_eq!(essential(&full), road);
    }
}
