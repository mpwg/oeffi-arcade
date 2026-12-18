use glam::{Vec2, Vec3};
use oeffi_arcade::{mesh::*, route::Route};

pub fn city(route: &Route) -> Mesh {
    let mut m = Mesh::default();
    let ground = |x, z| Vec3::new(x, -0.025, z);
    m.quad(
        ground(-500., -500.),
        ground(-500., 950.),
        ground(900., 950.),
        ground(900., -500.),
        PAVING | 0xbcafa2,
    );
    for &[a, b, c] in &route.road {
        m.tri(xyz(a, 0.), xyz(b, 0.), xyz(c, 0.), ASPHALT | 0x747477);
    }
    for &[a, b] in &route.curbs {
        let v = (b - a) * 0.5;
        m.prism(
            xyz(a + v, 0.038),
            xyz(v, 0.),
            xyz(v.perp().normalize_or_zero() * 0.09, 0.),
            0.12,
            0xd3cabe,
        );
    }
    for house in &route.buildings {
        let l = &house.base;
        if l.len() < 3 {
            continue;
        }
        let h = house.height.max(2.);
        let mid = l.iter().copied().sum::<Vec2>() / l.len() as f32;
        let roof = xyz(mid, h + house.roof);
        let id = ((mid.x + mid.y * 3.).abs() * 5.) as usize;
        let wall = [
            0xe9dbbf, 0xeed6aa, 0xd0cebf, 0xdcbfa3, 0xeae3d8, 0xbecac8, 0xeac6b9,
        ][id % 7];
        for (&a, &b) in l.iter().zip(l.iter().cycle().skip(1)) {
            let w = a.distance(b);
            let floors = (h / 3.65).round().max(1.);
            m.facade(
                xyz(a, -0.1),
                xyz(b, -0.1),
                h + 0.1,
                (w / 3.15).round().max(1.),
                floors,
                wall,
            );
            m.tri(xyz(a, h), xyz(b, h), roof, 0x726768);
        }
    }
    m
}
