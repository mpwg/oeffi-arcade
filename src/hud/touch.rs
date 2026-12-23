// SPDX-License-Identifier: AGPL-3.0-or-later
use super::*;
use winit::{event::TouchPhase, keyboard::KeyCode};

#[derive(Default)]
pub struct Touches {
    steering: Option<(u64, egui::Vec2)>,
    pedals: Option<u64>,
    look: Option<(u64, Pos2)>,
    tap: Option<(u64, KeyCode)>,
}

struct Layout {
    wheel: Pos2,
    brake: Rect,
    gas: Rect,
    buttons: [Option<(Rect, KeyCode, &'static str)>; 3],
}

impl Layout {
    fn new(w: f32, h: f32, play: &Play) -> Self {
        use KeyCode::*;
        let control = |x, width| Rect::from_center_size(pos2(x, h - 84.), vec2(width, 120.));
        let button = |dx, key, label| {
            let (y, size) = if play.game.finished {
                (h / 2. + 142., vec2(232., 76.))
            } else {
                (h - 84., vec2(164., 84.))
            };
            Some((
                Rect::from_center_size(pos2(w / 2. + dx, y), size),
                key,
                label,
            ))
        };
        let buttons = if play.game.finished {
            [
                button(-124., Digit1, "Kurve üben"),
                button(124., Digit2, "Ganze Fahrt"),
                None,
            ]
        } else if play.game.auto {
            [
                button(-88., KeyC, "Kamera"),
                button(88., KeyT, "Türen auto"),
                None,
            ]
        } else {
            [
                button(-176., KeyC, "Kamera"),
                button(0., KeyT, "Türen manuell"),
                button(176., Space, "Türen"),
            ]
        };
        Self {
            wheel: pos2(136., h - 136.),
            brake: control(w - 252., 144.),
            gas: control(w - 96., 144.),
            buttons,
        }
    }

    fn button(&self, pt: Pos2) -> Option<KeyCode> {
        self.buttons
            .iter()
            .flatten()
            .find_map(|&(rect, key, _)| rect.contains(pt).then_some(key))
    }
}

const RIM: f32 = 98.;
const LOCK: f32 = std::f32::consts::FRAC_PI_2;

impl Play {
    pub fn cancel_touches(&mut self) {
        if self.touches.look.is_some() {
            self.keys.look = glam::Vec2::ZERO;
        }
        self.touches = Touches::default();
        self.keys.touch = Default::default();
        self.cancel_pointer();
    }

    pub fn touch(&mut self, size: [u32; 2], id: u64, position: glam::Vec2, phase: TouchPhase) {
        use TouchPhase::*;
        if phase == Cancelled || size.contains(&0) {
            self.cancel_touches();
            return;
        }
        // Auch beim Loslassen über dem Pausensymbol das gehaltene Pedal freigeben.
        if phase != Moved {
            let menu = self.pointer(size, Some(id), position, phase == Started);
            if menu && phase == Started {
                return;
            }
        }
        if self.keys.paused {
            return;
        }
        let scale = options::screen_scale(size);
        let pt = pos2(position.x, position.y) / scale;
        let layout = Layout::new(size[0] as f32 / scale, size[1] as f32 / scale, self);
        let t = &mut self.touches;
        // Der erste Kontakt bestimmt, was dieser Finger bis zum Loslassen steuert.
        if phase == Started {
            if let Some(key) = layout.button(pt) {
                t.tap.get_or_insert((id, key));
            } else if self.game.finished {
                return;
            } else if layout.wheel.distance(pt) <= RIM + 18. {
                t.steering.get_or_insert((id, pt - layout.wheel));
            } else if layout.gas.contains(pt) || layout.brake.contains(pt) {
                t.pedals.get_or_insert(id);
            } else {
                t.look.get_or_insert((id, pt));
            }
        }
        let held = phase != Ended;
        if let Some((source, previous)) = t.steering
            && source == id
        {
            let current = pt - layout.wheel;
            t.steering = held.then_some((id, current));
            if !held {
                self.keys.touch.steer = 0.;
            } else if previous.length() > 26. && current.length() > 26. {
                // Relativ zum Griffpunkt drehen. Beim Durchqueren der Nabe
                // ist die Richtung unbestimmt, deshalb dort neu ansetzen.
                let delta = current.rot90().dot(previous).atan2(previous.dot(current));
                if delta.abs() <= LOCK {
                    let steer = &mut self.keys.touch.steer;
                    *steer = (*steer + delta / LOCK).clamp(-1., 1.);
                }
            }
        } else if t.pedals == Some(id) {
            t.pedals = held.then_some(id);
            self.keys.touch.throttle = f32::from(held && layout.gas.contains(pt));
            self.keys.touch.brake = f32::from(held && layout.brake.contains(pt));
        } else if let Some((source, previous)) = t.look
            && source == id
        {
            t.look = held.then_some((id, pt));
            if held {
                let delta = pt - previous;
                self.keys.turn(glam::vec2(delta.x, delta.y) * 0.004);
            } else {
                self.keys.look = glam::Vec2::ZERO;
            }
        } else if !held
            && let Some((source, key)) = t.tap
            && source == id
        {
            t.tap = None;
            if layout.button(pt) == Some(key) {
                self.key(key);
            }
        }
    }
}

pub(super) fn paint(p: &Painter, play: &Play, w: f32, h: f32) {
    let l = Layout::new(w, h, play);
    let button = |r: Rect, label, active, color| {
        panel(p, r, 18);
        if active {
            p.rect_filled(r, 18, color);
        }
        center(
            p,
            r.center().x,
            r.center().y,
            label,
            22.,
            if active { C::BLACK } else { color },
        );
    };
    for (r, key, label) in l.buttons.into_iter().flatten() {
        button(
            r,
            label,
            play.touches.tap.is_some_and(|(_, k)| k == key),
            TURQUOISE,
        );
    }
    if play.game.finished {
        return;
    }
    let input = play.keys.touch;
    button(l.brake, "Bremse", input.brake > 0., GOLD);
    button(l.gas, "Gas", input.throttle > 0., GREEN);
    let c = l.wheel;
    let angle = input.steer * LOCK;
    let at = |offset: f32, radius: f32| c + egui::Vec2::angled(angle + offset) * radius;
    let ink = C::from_rgba_unmultiplied(11, 21, 34, 236);
    let accent = if play.touches.steering.is_some() {
        TURQUOISE
    } else {
        SOFT
    };
    p.circle_filled(c, RIM, C::from_black_alpha(54));
    for offset in [0., LOCK, 2. * LOCK] {
        p.line_segment([c, at(offset, RIM)], (22., ink));
        p.line_segment([at(offset, 32.), at(offset, 81.)], (5., accent));
    }
    p.circle_stroke(c, RIM, (22., ink));
    p.circle_stroke(c, RIM + 10., (2., accent));
    p.circle_filled(c, 33., ink);
    p.circle_stroke(c, 27., (2., accent));
    p.line_segment([at(-LOCK, RIM - 9.), at(-LOCK, RIM + 9.)], (10., TURQUOISE));
}

#[cfg(test)]
mod tests {
    use super::*;
    use TouchPhase::*;
    use glam::vec2;

    fn tap(play: &mut Play, x: f32, y: f32) {
        for phase in [Started, Ended] {
            play.touch([1280, 720], 8, vec2(x, y), phase);
        }
    }

    #[test]
    fn line_button_starts_a_new_trip_without_pressing_a_pedal() {
        let mut play = Play::line(false, true);
        use crate::menu::Line;
        for (line, x) in [
            (Line::Essling, 980.),
            (Line::Wegmayersiedlung, 1080.),
            (Line::Seestadt, 1185.),
            (Line::Hauptbahnhof, 880.),
        ] {
            tap(&mut play, 1040., 59.);
            tap(&mut play, x, 300.);
            assert!(play.keys.paused);
            assert_ne!(play.route.service, line);
            tap(&mut play, 1030., 398.);
            assert_eq!(play.route.service, line);
            assert!(!play.keys.paused);
            assert_eq!(play.keys.touch.throttle, 0.);
        }
    }

    #[test]
    fn fingers_steer_and_change_pedals_independently() {
        let mut play = Play::new(true, true);
        let size = [2400, 1080];
        let c = vec2(204., 876.);
        play.touch(size, 3, c + vec2(0., -147.), Started);
        assert_eq!(play.keys.touch.steer, 0.);
        play.touch(size, 3, c + vec2(-147., 0.), Moved);
        play.touch(size, 5, vec2(2256., 954.), Started);
        let input = play.keys.read(&play.game, 0.02);
        assert_eq!((input.steer, input.throttle, input.brake), (-1., 1., 0.));
        play.tick(0.05);
        assert!(play.game.bus.speed > 0.);
        play.touch(size, 3, c + vec2(0., -147.), Moved);
        play.touch(size, 3, c + vec2(100., -100.), Moved);
        play.touch(size, 5, vec2(2022., 954.), Moved);
        let input = play.keys.read(&play.game, 0.02);
        assert!((input.steer - 0.5).abs() < 1e-5);
        assert_eq!((input.throttle, input.brake), (0., 1.));
        play.touch(size, 3, vec2(2022., 954.), Ended);
        assert_eq!(play.keys.touch.steer, 0.);
        assert_eq!(play.keys.touch.brake, 1.);
        play.touch(size, 5, vec2(2040., 89.), Ended);
        assert_eq!(play.keys.touch.brake, 0.);
        assert!(!play.keys.paused);
    }

    #[test]
    fn wheel_crosses_angle_wrap_and_ignores_hub_and_other_fingers() {
        let mut play = Play::new(true, true);
        let size = [1280, 720];
        let c = vec2(136., 584.);
        play.touch(size, 1, c + vec2(-70., 70.), Started);
        play.touch(size, 2, c + vec2(90., 0.), Started);
        play.touch(size, 2, c + vec2(0., 90.), Moved);
        assert_eq!(play.keys.touch.steer, 0.);
        play.touch(size, 1, c + vec2(-70., -70.), Moved);
        assert_eq!(play.keys.touch.steer, 1.);
        play.touch(size, 1, c, Moved);
        play.touch(size, 1, c + vec2(90., 0.), Moved);
        assert_eq!(play.keys.touch.steer, 1.);
        play.touch(size, 1, c, Cancelled);
        assert_eq!(play.keys.touch.steer, 0.);
    }

    #[test]
    fn pause_and_cancellation_release_controls_without_rearming_on_move() {
        let mut play = Play::new(true, true);
        let size = [1280, 720];
        let gas = vec2(1184., 636.);
        play.touch(size, 1, gas, Started);
        tap(&mut play, 1040., 59.);
        assert!(play.keys.paused);
        assert_eq!(play.keys.touch.throttle, 0.);
        tap(&mut play, 980., 118.);
        tap(&mut play, 1190., 210.);
        assert_eq!(
            play.menu.settings.quality,
            crate::menu::PROFILES.last().copied()
        );
        tap(&mut play, 942., 616.);
        assert!(!play.keys.paused);
        play.touch(size, 1, gas, Moved);
        assert_eq!(play.keys.touch.throttle, 0.);
        play.touch(size, 2, gas, Started);
        play.touch(size, 3, vec2(600., 300.), Started);
        play.touch(size, 3, vec2(650., 300.), Moved);
        assert!(play.keys.look.x > 0.);
        play.touch(size, 2, gas, Cancelled);
        assert_eq!(play.keys.look, glam::Vec2::ZERO);
        assert_eq!(play.keys.touch.throttle, 0.);
    }

    #[test]
    fn holding_the_brake_reverses_and_restart_releases_it() {
        let mut play = Play::new(true, true);
        let brake = vec2(1028., 636.);
        play.touch([1280, 720], 2, brake, Started);
        for _ in 0..15 {
            play.tick(0.05);
        }
        assert!(play.keys.reversing() && play.game.bus.speed < 0.);
        play.key(KeyCode::KeyR);
        play.touch([1280, 720], 2, brake, Moved);
        assert_eq!(play.keys.touch.brake, 0.);
        assert!(!play.keys.reversing());
    }

    #[test]
    fn painted_buttons_switch_camera_and_doors_and_start_another_trip() {
        let mut play = Play::line(false, true);
        let press = |play: &mut Play, label: &str| {
            let mut out = egui::Context::default().run_pass(Default::default(), |ctx| {
                paint(&ctx.debug_painter(), play, 1280., 720.)
            });
            out.textures_delta.clear();
            let pos = out
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    Shape::Text(t) if t.galley.text() == label => {
                        Some(t.visual_bounding_rect().center())
                    }
                    _ => None,
                })
                .expect("Beschriftung fehlt");
            tap(play, pos.x, pos.y);
        };
        press(&mut play, "Kamera");
        assert!(play.keys.cockpit);
        press(&mut play, "Türen auto");
        assert!(!play.game.auto);
        press(&mut play, "Türen");
        play.tick(0.05);
        assert!(play.game.boarding().is_some());
        play.game.finished = true;
        press(&mut play, "Kurve üben");
        assert!(!play.game.finished && play.game.practice);
        play.game.finished = true;
        press(&mut play, "Ganze Fahrt");
        assert!(!play.game.finished && !play.game.practice);
    }
}
