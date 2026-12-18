// SPDX-License-Identifier: AGPL-3.0-or-later
use glam::Vec2;
use oeffi_arcade::{
    game::{Game, Input},
    route::Route,
};
#[cfg(not(target_os = "android"))]
use sdl3::{
    gamepad::{Axis, Button, Gamepad},
    joystick::JoystickId,
};
#[cfg(not(target_os = "android"))]
use std::collections::HashMap;
use std::collections::HashSet;
use winit::keyboard::KeyCode;

#[derive(Default)]
enum AutoReverse {
    #[default]
    Ready,
    Holding(f32),
    Active,
    WaitForRelease,
}

#[derive(Default)]
pub struct Controls {
    pub cockpit: bool,
    pub look: Vec2,
    pub paused: bool,
    pub reverse: bool,
    pub silent: bool,
    pub held: HashSet<KeyCode>,
    pub touch: Input,
    pub pad: bool,
    #[cfg(not(target_os = "android"))]
    pub horn: bool,
    door: bool,
    stick: Input,
    auto_reverse: AutoReverse,
}
impl Controls {
    pub fn press(&mut self, code: KeyCode, game: &mut Game, route: &Route) {
        use KeyCode::*;
        match code {
            KeyR | Digit1 | Digit2 | Enter => {
                let practice = match code {
                    Digit1 => true,
                    Digit2 => false,
                    _ => game.practice,
                };
                *game = Game::new(route, practice, game.auto);
                self.reverse = false;
                self.cancel_auto_reverse();
                self.door = false;
                self.look = Vec2::ZERO;
                self.paused = false;
            }
            KeyC => {
                self.cockpit = !self.cockpit;
                self.look = Vec2::ZERO;
            }
            KeyT => game.auto = !game.auto,
            KeyM => self.silent = !self.silent,
            KeyP | Escape => {
                self.paused = !self.paused;
                self.cancel_auto_reverse();
            }
            KeyQ => {
                self.reverse = !self.reverse;
                self.cancel_auto_reverse();
            }
            Space => self.door = true,
            _ => {}
        }
    }

    pub fn reversing(&self) -> bool {
        self.reverse || matches!(self.auto_reverse, AutoReverse::Active)
    }

    fn brake(&self) -> f32 {
        if self.held.contains(&KeyCode::KeyS) || self.held.contains(&KeyCode::ArrowDown) {
            1.
        } else {
            self.stick.brake.max(self.touch.brake)
        }
    }

    fn cancel_auto_reverse(&mut self) {
        self.auto_reverse = if self.brake() > 0. {
            AutoReverse::WaitForRelease
        } else {
            AutoReverse::Ready
        };
    }

    pub fn read(&mut self, game: &Game, dt: f32) -> Input {
        use AutoReverse::*;
        use KeyCode::*;
        let key = |a, b| f32::from(self.held.contains(&a) || self.held.contains(&b));
        let turn = key(KeyD, ArrowRight) - key(KeyA, ArrowLeft);
        let throttle = key(KeyW, ArrowUp)
            .max(self.stick.throttle)
            .max(self.touch.throttle);
        let brake = self.brake();
        let blocked = self.reverse
            || self.paused
            || game.finished
            || game.next == 0
            || game.boarding().is_some()
            || game.waiting_at_signal()
            || game.waiting_for_doors();
        self.auto_reverse = match self.auto_reverse {
            _ if brake == 0. => Ready,
            WaitForRelease => WaitForRelease,
            _ if blocked => WaitForRelease,
            _ if throttle > 0. => Ready,
            // Nach einem Aufprall oder dem Zurücksetzen auf die Strecke nicht erneut anfahren.
            Active if game.bus.speed == 0. => WaitForRelease,
            Active => Active,
            _ if game.bus.speed != 0. => Ready,
            Holding(t) if t + dt >= 0.5 => Active,
            Holding(t) => Holding(t + dt),
            Ready => Holding(dt),
        };
        let (throttle, brake) = match self.auto_reverse {
            Active => (brake, 0.),
            _ if !self.reverse && game.bus.speed < 0. => (0., 1.),
            _ => (throttle, brake),
        };
        Input {
            throttle,
            brake,
            steer: if turn != 0. {
                turn
            } else if self.touch.steer != 0. {
                self.touch.steer
            } else {
                self.stick.steer
            },
            door: std::mem::take(&mut self.door),
            reverse: self.reversing(),
        }
    }
    pub fn turn(&mut self, d: Vec2) {
        self.look = (self.look + d).clamp(Vec2::new(-2.2, -0.65), Vec2::new(2.2, 0.65));
    }
}
#[cfg(not(target_os = "android"))]
impl Controls {
    fn controller_button(button: Button, paused: bool) -> Option<KeyCode> {
        use KeyCode::*;
        Some(match (button, paused) {
            (Button::North, _) => KeyC,
            (Button::South, true) => Enter,
            (Button::East, true) => Escape,
            (Button::RightShoulder, true) => Tab,
            (Button::DPadUp, true) => ArrowUp,
            (Button::DPadDown, true) => ArrowDown,
            (Button::DPadLeft, true) => ArrowLeft,
            (Button::DPadRight, true) => ArrowRight,
            (Button::South, false) => Space,
            (Button::West, false) => KeyQ,
            (Button::Back, false) => KeyR,
            (Button::LeftShoulder, false) => F3,
            (Button::RightShoulder, false) => KeyT,
            (Button::DPadLeft, false) => Digit1,
            (Button::DPadRight, false) => Digit2,
            _ => return None,
        })
    }
    fn axis(axis: Axis, v: i16) -> f32 {
        let d = if matches!(axis, Axis::TriggerRight | Axis::TriggerLeft) {
            0.025
        } else {
            0.14
        };
        let raw = f32::from(v) / 32767.;
        raw.signum() * ((raw.abs() - d) / (1. - d)).clamp(0., 1.)
    }
}

#[cfg(not(target_os = "android"))]
pub struct Pad {
    system: sdl3::GamepadSubsystem,
    pump: sdl3::EventPump,
    devices: HashMap<JoystickId, Gamepad>,
    active: Option<JoystickId>,
    horn_source: Option<JoystickId>,
}

#[cfg(not(target_os = "android"))]
impl Pad {
    pub fn open(sdl: &sdl3::Sdl) -> anyhow::Result<Self> {
        let system = sdl.gamepad()?;
        let pump = sdl.event_pump()?;
        let mut pad = Self {
            system,
            pump,
            devices: HashMap::new(),
            active: None,
            horn_source: None,
        };
        pad.connect();
        Ok(pad)
    }
    fn connect(&mut self) {
        self.devices.retain(|_, pad| pad.connected());
        for id in self.system.gamepads().unwrap_or_default() {
            if let std::collections::hash_map::Entry::Vacant(slot) = self.devices.entry(id)
                && let Ok(pad) = self.system.open(id)
            {
                println!("Controller · {}", pad.name().unwrap_or_default());
                slot.insert(pad);
            }
        }
    }
    pub fn restore_focus(&mut self, c: &mut Controls) {
        // Gerätewechsel übernehmen, während der Abwesenheit aufgelaufene Befehle verwerfen.
        let _ = self.update(c, 0.);
    }
    pub fn update(&mut self, c: &mut Controls, dt: f32) -> Vec<KeyCode> {
        let mut actions = Vec::new();
        let mut buttons = Vec::new();
        let mut paused = c.paused;
        use sdl3::event::Event;
        let mut refresh = false;
        for event in self.pump.poll_iter() {
            match event {
                Event::GamepadAdded { .. } => {
                    refresh = true;
                    c.pad = true;
                }
                Event::GamepadRemoved { .. } => refresh = true,
                Event::GamepadAxisMotion {
                    which, axis, value, ..
                } if axis != Axis::LeftY && Controls::axis(axis, value).abs() > 0. => {
                    self.active = Some(which);
                }
                Event::GamepadButtonDown { which, button, .. } => {
                    self.active = Some(which);
                    c.pad = true;
                    // SDL meldet gleichzeitig gedrückte Tasten teils vor Start.
                    if button == Button::Start {
                        paused = !paused;
                        actions.push(KeyCode::KeyP);
                    } else {
                        buttons.push((which, button));
                    }
                }
                _ => {}
            }
        }
        for (which, button) in buttons {
            // Nur ein im Fahrbetrieb gedrücktes B darf die Hupe auslösen.
            if button == Button::East {
                self.horn_source = (!paused).then_some(which);
            }
            // Ein letzter Tastendruck im Menü darf beim Fortsetzen die Fahrt nicht neu starten.
            if c.paused
                && !paused
                && matches!(button, Button::Back | Button::DPadLeft | Button::DPadRight)
            {
                continue;
            }
            if let Some(key) = Controls::controller_button(button, paused) {
                actions.push(key);
            }
        }
        if refresh {
            self.connect();
            if self
                .active
                .is_some_and(|id| !self.devices.contains_key(&id))
            {
                self.active = None;
                c.look = Vec2::ZERO;
                c.paused |= c.pad;
                c.pad = false;
                actions.clear();
            }
            c.pad &= !self.devices.is_empty();
        }
        c.stick = Input::default();
        c.horn = false;
        if let Some(pad) = self.active.and_then(|id| self.devices.get(&id)) {
            let value = |axis| Controls::axis(axis, pad.axis(axis));
            c.stick.throttle = value(Axis::TriggerRight);
            c.stick.brake = value(Axis::TriggerLeft);
            c.stick.steer = value(Axis::LeftX);
            let d = Vec2::new(value(Axis::RightX), value(Axis::RightY));
            if d != Vec2::ZERO {
                c.turn(d * dt * 2.35);
            } else if c.pad {
                c.look *= (-dt * 6.).exp();
            }
            c.horn = self.horn_source == self.active && pad.button(Button::East);
            if c.stick.throttle > 0. || c.stick.brake > 0. || c.stick.steer != 0. || d != Vec2::ZERO
            {
                c.pad = true;
            }
        }
        actions
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::Play;
    use KeyCode::*;

    fn advance(play: &mut Play, frames: usize) {
        for _ in 0..frames {
            play.tick(0.05);
        }
    }

    #[test]
    fn braking_for_a_red_light_does_not_accidentally_engage_reverse() {
        let mut play = Play::line(false, true);
        let (p, f) = play.route.frame(359.);
        play.game.bus = oeffi_arcade::drive::Bus::new(p, f.x.atan2(-f.y));
        play.game.next = 2;
        play.keys.held.insert(KeyS);
        advance(&mut play, 20);
        assert!(play.game.waiting_at_signal());
        assert!(!play.keys.reversing());
        advance(&mut play, 180);
        assert!(!play.game.waiting_at_signal());
        assert_eq!(play.game.bus.pos, p);
        assert!(!play.keys.reversing());
        play.keys.held.remove(&KeyS);
        play.keys.held.insert(KeyW);
        advance(&mut play, 20);
        assert!(play.game.bus.speed > 0.);
    }

    #[test]
    fn holding_the_brake_waits_for_standstill_then_backs_up_until_released() {
        for key in [KeyS, ArrowDown] {
            let mut play = Play::new(true, true);
            play.game.bus.speed = 4.;
            play.keys.held.insert(key);
            advance(&mut play, 14);
            assert_eq!(play.game.bus.speed, 0., "{key:?}");
            let stopped = play.game.bus.pos;
            advance(&mut play, 7);
            assert_eq!(play.game.bus.pos, stopped, "{key:?}");
            advance(&mut play, 4);
            assert!(play.game.bus.speed < 0., "{key:?}");
            assert!(play.keys.reversing() && !play.keys.reverse);
            advance(&mut play, 12);
            assert!((play.game.bus.pos - stopped).dot(play.game.bus.forward()) < -0.5);
            play.keys.held.remove(&key);
            advance(&mut play, 10);
            assert_eq!(play.game.bus.speed, 0., "{key:?}");
            assert!(!play.keys.reversing());
            play.keys.held.insert(KeyW);
            advance(&mut play, 2);
            assert!(play.game.bus.speed > 0., "{key:?}");
        }
    }

    #[test]
    fn a_held_brake_keeps_the_bus_parked_during_and_after_boarding() {
        for auto in [true, false] {
            let mut play = Play::new(false, true);
            advance(&mut play, 80);
            play.game.auto = auto;
            let (pos, f) = play.route.frame(play.route.at[1]);
            play.game.bus = oeffi_arcade::drive::Bus::new(pos, f.x.atan2(-f.y));
            play.keys.held.insert(KeyS);
            advance(&mut play, 20);
            assert_eq!(play.game.bus.pos, pos, "auto={auto}");
            if !auto {
                play.key(Space);
            }
            advance(&mut play, 65);
            if !auto {
                play.key(Space);
            }
            advance(&mut play, 40);
            assert!(play.game.done[1]);
            assert_eq!(play.game.bus.pos, pos, "auto={auto}");
            assert!(!play.keys.reversing());
            play.keys.held.remove(&KeyS);
            advance(&mut play, 1);
            play.keys.held.insert(KeyS);
            advance(&mut play, 12);
            assert!(play.game.bus.speed < 0., "auto={auto}");
        }
    }

    #[test]
    fn pause_and_restart_require_releasing_the_brake_before_backing_up() {
        for key in [KeyP, KeyR] {
            let mut play = Play::new(true, true);
            play.keys.held.insert(KeyS);
            advance(&mut play, 8);
            play.key(key);
            if key == KeyP {
                advance(&mut play, 20);
                play.key(KeyP);
            }
            advance(&mut play, 20);
            assert_eq!(play.game.bus.speed, 0., "{key:?}");
            assert!(!play.keys.reversing());
        }
    }

    #[test]
    fn a_fresh_brake_press_after_restart_can_back_up() {
        let mut play = Play::new(false, true);
        play.key(Digit1);
        play.keys.held.insert(KeyS);
        advance(&mut play, 14);
        assert!(play.game.bus.speed < 0.);
    }

    #[test]
    fn returning_to_the_route_ends_the_reverse_manoeuvre() {
        let mut play = Play::new(true, true);
        let start = play.game.bus.pos;
        play.keys.held.insert(KeyS);
        advance(&mut play, 40);
        assert!(play.game.bus.speed < 0.);
        advance(&mut play, 48);
        assert_eq!(play.game.bus.pos, start);
        assert!(!play.keys.reversing());
    }

    #[test]
    fn manual_reverse_uses_gas_to_back_up_and_brake_to_stop() {
        let mut play = Play::new(true, true);
        play.key(KeyQ);
        play.keys.held.insert(KeyW);
        advance(&mut play, 8);
        assert!(play.keys.reverse && play.game.bus.speed < 0.);
        play.keys.held.clear();
        play.keys.held.insert(KeyS);
        advance(&mut play, 25);
        assert!(play.keys.reversing() && play.game.bus.speed == 0.);
        play.key(KeyQ);
        advance(&mut play, 20);
        assert!(!play.keys.reversing() && play.game.bus.speed == 0.);
        play.keys.held.clear();
        play.keys.held.insert(KeyW);
        advance(&mut play, 4);
        assert!(play.game.bus.speed > 0.);
    }

    #[test]
    fn mouse_and_camera_never_steer_or_reset_the_bus() {
        let r = Route::vienna();
        let mut game = Game::new(&r, true, true);
        game.bus.speed = 8.;
        let mut c = Controls::default();
        c.press(KeyC, &mut game, &r);
        c.turn(Vec2::new(0.5, -0.1));
        assert!(c.cockpit && c.look.x > 0.);
        assert_eq!(c.read(&game, 0.05).steer, 0.);
        assert_eq!(game.bus.speed, 8.);
    }
    #[test]
    fn pedals_are_held_and_the_door_button_is_an_impulse() {
        let r = Route::vienna();
        let mut game = Game::new(&r, false, false);
        let mut c = Controls::default();
        c.held.extend([KeyW, KeyA]);
        c.press(Space, &mut game, &r);
        assert!(c.read(&game, 0.05).door);
        let input = c.read(&game, 0.05);
        assert!(!input.door && input.throttle > 0.99 && input.steer < -0.99);
        c.press(KeyT, &mut game, &r);
        assert!(game.auto);
        c.press(KeyP, &mut game, &r);
        assert!(c.paused);
    }
    #[cfg(not(target_os = "android"))]
    #[test]
    fn controller_has_deadzone_and_analog_pedals() {
        assert_eq!(
            Controls::controller_button(Button::South, false),
            Some(Space)
        );
        assert_eq!(
            Controls::controller_button(Button::North, false),
            Some(KeyC)
        );
        assert_eq!(Controls::axis(Axis::LeftX, 1200), 0.);
        assert!(Controls::axis(Axis::LeftX, -32767) < -0.99);
        assert!((0.4..0.6).contains(&Controls::axis(Axis::TriggerRight, 16384)));
    }
}

#[cfg(test)]
mod tastatur;
#[cfg(all(test, not(target_os = "android")))]
mod xbox;
