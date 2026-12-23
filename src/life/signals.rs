// SPDX-License-Identifier: AGPL-3.0-or-later
//! Eine Uhr pro Kreuzung für Bus, Querverkehr und Schutzweg.
use crate::{
    assets,
    drive::{Bus, FRONT_OVERHANG, HALF_WIDTH},
    mesh::{Mesh, xyz},
    model::Model,
    route::{Line, Route},
};
use anyhow::{Result, ensure};
use glam::Vec2;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
struct Models {
    mast: Model,
    red: Model,
    amber: Model,
    green: Model,
    stop: Model,
}

fn models() -> Result<&'static Models> {
    static DATA: OnceLock<Result<Models, String>> = OnceLock::new();
    DATA.get_or_init(|| assets::load_json("leben/ampel.json").map_err(|e| format!("{e:#}")))
        .as_ref()
        .map_err(|e| anyhow::anyhow!("{e}"))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Light {
    Red,
    RedAmber,
    Green,
    Amber,
}

#[derive(Deserialize)]
struct Crossing {
    line: f32,
    clear: f32,
    pole: Vec2,
    walk: [Vec2; 2],
    cross: Option<[Vec2; 2]>,
    /// Rufabstand der Busbevorzugung (m).
    advance: f32,
    /// Unterschiedliche Startphasen bei jeder neuen Fahrt reproduzieren.
    offset: f32,
}

fn load(line: Line) -> Result<Vec<Crossing>> {
    let path = if line == Line::Hauptbahnhof {
        "leben/knoten.json".to_owned()
    } else {
        line.file("-knoten.json")
    };
    let list: Vec<Crossing> = assets::load_json(&path)?;
    let mut previous = 0.;
    for c in &list {
        ensure!(
            previous < c.line
                && c.line < c.clear
                && c.advance > 0.
                && c.walk[0].distance(c.walk[1]) > 1.
                && c.cross.is_none_or(|[a, b]| a.distance(b) > 1.),
            "Ungültige Querung bei {} m",
            c.line
        );
        previous = c.clear;
    }
    Ok(list)
}

pub(super) fn validate() -> Result<()> {
    models()?;
    for line in crate::route::LINES {
        load(line)?;
    }
    Ok(())
}

pub(super) struct Junction {
    site: Crossing,
    /// Sekunde 0 ist die Freigabe der Querungen, erst danach die des Busses.
    phase: f32,
    red: f32,
    returning: bool,
    pub(super) line: Vec2,
    pub(super) forward: Vec2,
}

const CHANGE: f32 = 0.9;
const GREEN: f32 = 11.;
const AMBER: f32 = 2.;

impl Junction {
    pub(super) fn light(&self) -> Light {
        if self.phase < self.red {
            Light::Red
        } else if self.phase < self.red + CHANGE {
            Light::RedAmber
        } else if self.phase < self.red + CHANGE + GREEN {
            Light::Green
        } else {
            Light::Amber
        }
    }

    fn step(&mut self, dt: f32, bus: &Bus, s: f32) {
        let green = self.red + CHANGE;
        let distance = self.site.line - s - FRONT_OVERHANG;
        // Auch bei Höchstgeschwindigkeit vor dem spätesten Bremspunkt anfordern.
        let request = self.site.advance.max(bus.speed.max(0.).powi(2) / 7. + 6.);
        // Die Vorderachse allein reicht beim Abbiegen nicht. Erst deutlich nach
        // dem letzten Schutzweg und bei freier Schleppkurve wieder umschalten.
        let in_use = s < self.site.clear + bus.kind.tail() + 3.
            || bus.hits(self.site.walk)
            || self.site.cross.is_some_and(|edge| bus.hits(edge));
        if in_use && distance <= request {
            // Laufende Querungen vollständig abwickeln. Ist die Kreuzung schon
            // belegt (z.B. nach dem Zurücksetzen), keine neue Querung beginnen.
            if self.phase >= green || distance < 0. {
                self.phase = green;
            } else {
                self.phase = (self.phase + dt).min(green);
            }
        } else {
            let cycle = green + GREEN + AMBER;
            let elapsed = self.phase + dt;
            if (elapsed % (2. * cycle)) >= cycle {
                self.returning = !self.returning;
            }
            self.phase = elapsed % cycle;
        }
    }

    fn gap(&self, bus: &Bus) -> f32 {
        // Die in Fahrtrichtung vorderste Ecke muss diesseits der Linie bleiben.
        let f = bus.forward();
        let nose = bus.pos + f * FRONT_OVERHANG;
        (self.line - nose).dot(self.forward) - HALF_WIDTH * f.perp_dot(self.forward).abs()
    }
}

pub(crate) struct Signals {
    pub(super) junctions: Vec<Junction>,
    stop: Option<usize>,
    pub(crate) assisted: bool,
}

impl Signals {
    pub(super) fn draw(&self, mesh: &mut Mesh, bus: &Bus, time: f32) {
        let m = models().expect("Ampelmodelle");
        for (i, j) in self.junctions.iter().enumerate() {
            if j.line.distance_squared(bus.pos) > 140. * 140. {
                continue;
            }
            let pole = super::transform(xyz(j.site.pole, 0.), j.forward);
            m.mast.place(mesh, pole);
            m.stop
                .place(mesh, super::transform(xyz(j.line, 0.), j.forward));
            match j.light() {
                Light::Red => m.red.place(mesh, pole),
                Light::RedAmber => {
                    m.red.place(mesh, pole);
                    m.amber.place(mesh, pole);
                }
                Light::Amber => m.amber.place(mesh, pole),
                Light::Green => m.green.place(mesh, pole),
            }

            let [mut a, mut b] = j.site.walk;
            if j.returning {
                std::mem::swap(&mut a, &mut b);
            }
            let crossing = j.light() == Light::Red;
            let distance = (j.phase * 1.55).min(a.distance(b));
            let forward = (b - a).normalize();
            let pos = a + forward * distance.min(a.distance(b));
            if pos.distance_squared(bus.pos) < 110. * 110. {
                super::passenger(
                    mesh,
                    super::Pose {
                        feet: xyz(pos, super::PAVEMENT),
                        facing: if crossing { forward } else { -forward },
                        stride: (distance < a.distance(b)).then_some(distance),
                    },
                    i + 1,
                    time,
                    bus,
                );
            }
            if let Some([a, b]) = j.site.cross {
                let forward = (b - a).normalize();
                let center = (a + 2. * forward).lerp(b - 2. * forward, (j.phase / j.red).min(1.));
                if center.distance_squared(bus.pos) < 110. * 110. {
                    super::Car {
                        center,
                        forward,
                        variant: i,
                        travel: crossing.then_some((a + 2. * forward).distance(center)),
                    }
                    .draw(mesh, bus.pos);
                }
            }
        }
    }

    pub(crate) fn new(route: &Route) -> Self {
        let sites = load(route.service).expect("Ampelstandorte");
        // Die Kurzkarte des 13A hat einen anderen Ursprung für die Streckenmeter.
        let shift = super::traffic::shift(route);
        let mut junctions = Vec::new();
        for mut site in sites {
            site.line -= shift;
            site.clear -= shift;
            if site.line < 0. || site.line > *route.at.last().unwrap() {
                continue;
            }
            let (line, forward) = route.frame(site.line);
            let red = (site.walk[0].distance(site.walk[1]) / 1.55).max(5.);
            let phase = site.offset % (red + CHANGE + GREEN + AMBER);
            junctions.push(Junction {
                site,
                phase,
                red,
                returning: false,
                line,
                forward,
            });
        }
        Self {
            junctions,
            stop: None,
            assisted: false,
        }
    }

    pub(crate) fn step(&mut self, dt: f32, bus: &Bus, s: f32) {
        let before = self.stop;
        self.stop = None;
        for (i, j) in self.junctions.iter_mut().enumerate() {
            if (s - j.site.line).abs() > 200. {
                continue;
            }
            j.step(dt, bus, s);
            let ahead = j.site.line - s;
            if self.stop.is_none()
                && (0.0..45.).contains(&ahead)
                && j.light() != Light::Green
                && j.gap(bus) >= 0.
            {
                self.stop = Some(i);
            }
        }
        if self.stop != before {
            self.assisted = false;
        }
    }

    pub(crate) fn waiting(&self) -> bool {
        self.stop.is_some()
    }

    pub(crate) fn brake(&mut self, bus: &Bus, pedal: f32) -> f32 {
        let Some(i) = self.stop else { return pedal };
        let gap = self.junctions[i].gap(bus);
        // Mit rund 4 m/s² bis 80 cm vor der Linie abbremsen. Der Fahrer
        // behält die stärkere Bremsung. Nie eine additive Vollbremsung.
        if gap <= 0.85 + bus.speed * bus.speed / 8. {
            self.assisted |= pedal < 0.62;
            pedal.max(0.62)
        } else {
            pedal
        }
    }

    pub(crate) fn crossed(&self, bus: &Bus) -> bool {
        self.stop.is_some_and(|i| self.junctions[i].gap(bus) < 0.1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{Game, Input};

    #[test]
    fn green_is_extended_until_the_trailer_clears_the_last_crossing() {
        let r = Route::full();
        let mut game = Game::new(&r, false, false);
        // Beim Halt Kolschitzkygasse steht der Nachläufer noch am Schutzweg.
        let stop = 16;
        game.next = stop;
        let s = r.at[stop];
        let (p, f) = r.frame(s);
        game.bus = Bus::new(p, f.x.atan2(-f.y));
        assert!(r.crossings.iter().any(|&(a, b, _)| game.bus.hits([a, b])));
        let index = game
            .signals
            .junctions
            .iter()
            .rposition(|j| j.site.line < s)
            .unwrap();
        let j = &mut game.signals.junctions[index];
        j.phase = j.red + CHANGE + GREEN - 0.1;
        game.step(
            &r,
            0.2,
            Input {
                door: true,
                ..Input::default()
            },
            &[],
        );
        for _ in 0..40 {
            game.step(&r, 1., Input::default(), &[]);
            assert_eq!(game.signals.junctions[index].light(), Light::Green);
            assert!(game.boarding().is_some());
        }
        let (p, f) = r.frame(s + 26.);
        let bus = Bus::new(p, f.x.atan2(-f.y));
        game.signals.step(GREEN + AMBER + 0.1, &bus, s + 26.);
        assert_eq!(game.signals.junctions[index].light(), Light::Red);
    }

    #[test]
    fn a_priority_request_never_starts_another_crossing() {
        let r = Route::full();
        let mut signals = Signals::new(&r);
        let j = &mut signals.junctions[1];
        let s = j.site.line - 18.;
        let (p, f) = r.frame(s);
        let bus = Bus::new(p, f.x.atan2(-f.y));
        j.step(j.red - 0.1, &bus, s);
        assert_eq!(j.light(), Light::Red);
        j.step(0.2, &bus, s);
        assert_eq!(j.light(), Light::RedAmber);
        j.step(CHANGE, &bus, s);
        assert_eq!(j.light(), Light::Green);
        j.step(90., &bus, s);
        assert_eq!(j.light(), Light::Green);
    }

    #[test]
    fn assistant_does_not_open_doors_when_a_stop_overlaps_a_red_light() {
        let mut r = Route::full();
        r.at[2] = 362.;
        r.stops[2] = r.frame(362.).0;
        let mut game = Game::new(&r, false, true);
        game.next = 2;
        let (p, f) = r.frame(346.);
        game.bus = Bus::new(p, f.x.atan2(-f.y));
        game.bus.speed = 8.;
        game.combo = 2;
        for _ in 0..300 {
            game.step(
                &r,
                1. / 60.,
                Input {
                    throttle: 1.,
                    ..Input::default()
                },
                &[],
            );
            assert_eq!(game.boarding(), None);
        }
        assert!(game.assisted_braking());
        assert_eq!(game.bus.speed, 0.);
        assert_eq!(game.combo, 2);
        assert!(game.contact.is_none());
        assert!(game.bus.pos.distance(r.stops[2]) < 1.6);
    }
}
