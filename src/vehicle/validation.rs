// SPDX-License-Identifier: AGPL-3.0-or-later
//! Anschlüsse des Grafikpakets an die vorhandene Fahrphysik.
use super::{Input, Mount, Rig, View, drive};
use anyhow::{Result, ensure};

impl Rig {
    pub(super) fn validate(&self) -> Result<()> {
        if let Some(s) = &self.suspension {
            ensure!(
                (0.2..=4.).contains(&s.frequency)
                    && (0.1..=1.).contains(&s.damping)
                    && s.wavelength > 0.
                    && (0.0..=1.).contains(&s.camera)
                    && (0.0..=0.05).contains(&s.travel)
                    && s.pitch.abs() <= 0.01
                    && s.roll.abs() <= 0.02,
                "Ungültige Federung"
            );
        }
        let d = &self.dimensions;
        let solo = self.bellows.is_none();
        let kind = if solo {
            drive::BusType::Solo
        } else {
            drive::BusType::Articulated
        };
        for (name, value, expected) in [
            ("Vorderer Überhang", d.front_overhang, drive::FRONT_OVERHANG),
            ("Radstand", d.wheelbase, drive::WHEELBASE),
            (
                "Gelenkposition",
                d.hitch,
                if solo { kind.tail() } else { drive::HITCH },
            ),
            (
                "Hinterachsposition",
                d.drawbar,
                if solo { 0. } else { drive::DRAWBAR },
            ),
            (
                "Nachläuferlänge",
                d.trailer_length,
                if solo { 0. } else { drive::TRAILER_LENGTH },
            ),
            ("Halbe Wagenbreite", d.half_width, drive::HALF_WIDTH),
            (
                "Halbe Gelenklänge",
                d.bellows_half,
                if solo { 0. } else { drive::BELLOWS_HALF },
            ),
        ] {
            ensure!(
                value == expected,
                "{name} des Modells ({value} m) passt nicht zur Fahrphysik ({expected} m)"
            );
        }
        ensure!(
            d.doors == kind.doors(),
            "Türmitten des Modells passen nicht zu den Einstiegen"
        );
        ensure!(
            self.eye.is_finite()
                && self.eye.x.abs() < d.half_width
                && self.eye.y > 0.
                && (-d.front_overhang..d.hitch - d.bellows_half).contains(&self.eye.z),
            "Fahrerposition außerhalb des Vorderwagens"
        );
        let display = &self.speed_display;
        ensure!(
            display.center.is_finite()
                && display.step.is_finite()
                && display.step.length_squared() > 0.,
            "Ungültige Ziffernabstände oder Position der Geschwindigkeitsanzeige"
        );

        let mut doors = vec![false; d.doors.len()];
        for (i, part) in self.parts.iter().enumerate() {
            ensure!(
                part.fine.is_none() || (part.show_if.is_none() && part.rotations.is_empty()),
                "Zusatzgeometrie benötigt einen festen Träger"
            );
            ensure!(part.offset.is_finite(), "Ungültiger Versatz an Teil {i}");
            for r in &part.rotations {
                ensure!(
                    r.axis.is_normalized()
                        && r.ratio.is_finite()
                        && r.ratio != 0.
                        && r.limit.is_none_or(|v| v.is_finite() && v > 0.),
                    "Ungültige Drehachse oder Übersetzung an Teil {i}"
                );
            }
            ensure!(
                !solo || !matches!(part.mount, Mount::Rear | Mount::RearAxle),
                "Solobus mit Nachläuferanschluss"
            );
            if let Mount::Door(index) = part.mount {
                ensure!(
                    index < doors.len(),
                    "Unbekannter Türanschluss {index} an Teil {i}"
                );
                doors[index] |= part.view != View::Cockpit
                    && part.rotations.iter().any(|r| r.input == Input::Door);
            }
        }
        ensure!(
            doors.into_iter().all(|v| v),
            "Bewegliche Tür an mindestens einem Einstieg fehlt"
        );
        for mount in [Mount::MiddleAxle, Mount::RearAxle] {
            if solo && mount == Mount::RearAxle {
                continue;
            }
            ensure!(
                self.parts
                    .iter()
                    .any(|p| p.mount == mount && p.view != View::Cockpit),
                "Modell für eine Achse fehlt"
            );
        }
        // Leuchten, Türen und Räder allein füllen die Kollisionsform nicht aus.
        for (mount, start, end, name) in [
            (
                Mount::Front,
                -d.front_overhang,
                d.hitch - d.bellows_half,
                "Vorderwagen",
            ),
            (Mount::Rear, d.bellows_half, d.trailer_length, "Nachläufer"),
        ] {
            if solo && mount == Mount::Rear {
                continue;
            }
            let mut min = glam::Vec3::splat(f32::INFINITY);
            let mut max = -min;
            for part in self.parts.iter().filter(|part| {
                part.mount == mount
                    && part.view != View::Cockpit
                    && part.show_if.is_none()
                    && part.rotations.is_empty()
            }) {
                for vertex in &part.mesh.vertices {
                    let p = part.offset + glam::Vec3::from(vertex.position);
                    min = min.min(p);
                    max = max.max(p);
                }
            }
            const TOLERANCE: f32 = 0.01;
            ensure!(
                min.x <= -d.half_width + TOLERANCE
                    && max.x >= d.half_width - TOLERANCE
                    && min.z <= start + TOLERANCE
                    && max.z >= end - TOLERANCE,
                "{name} fehlt oder erreicht die Anschlüsse der Fahrphysik nicht"
            );
        }
        ensure!(
            self.parts.iter().any(|p| p.view == View::Cockpit),
            "Fahrerplatz fehlt"
        );
        let mut front = false;
        let mut rear = false;
        let Some(bellows) = &self.bellows else {
            return Ok(());
        };
        for v in &bellows.vertices {
            let weight = v.position[2];
            ensure!(
                (0.0..=1.0).contains(&weight),
                "Ungültiges Gelenkgewicht {weight}"
            );
            front |= weight == 0.;
            rear |= weight == 1.;
        }
        ensure!(front && rear, "Faltenbalg muss an beiden Wagen anschließen");
        Ok(())
    }
}
