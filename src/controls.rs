use glam::Vec2;
use oeffi_arcade::{
    game::{Game, Input},
    route::Route,
};
use sdl3::{
    gamepad::{Axis, Button, Gamepad},
    joystick::JoystickId,
};
use std::collections::{HashMap, HashSet};
use winit::keyboard::KeyCode;

#[derive(Default)]
pub struct Controls {
    pub cockpit: bool,
    pub look: Vec2,
    pub paused: bool,
    pub reverse: bool,
    pub silent: bool,
    pub held: HashSet<KeyCode>,
    pub pad: bool,
    pub horn: bool,
    door: bool,
    stick: Input,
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
            KeyP | Escape => self.paused = !self.paused,
            KeyQ => self.reverse = !self.reverse,
            Space => self.door = true,
            _ => {}
        }
    }

    pub fn read(&mut self) -> Input {
        use KeyCode::*;
        let key = |a, b| f32::from(self.held.contains(&a) || self.held.contains(&b));
        let turn = key(KeyD, ArrowRight) - key(KeyA, ArrowLeft);
        Input {
            throttle: key(KeyW, ArrowUp).max(self.stick.throttle),
            brake: key(KeyS, ArrowDown).max(self.stick.brake),
            steer: if turn != 0. { turn } else { self.stick.steer },
            door: std::mem::take(&mut self.door),
            reverse: self.reverse,
        }
    }
    pub fn turn(&mut self, d: Vec2) {
        self.look = (self.look + d).clamp(Vec2::new(-2.2, -0.65), Vec2::new(2.2, 0.65));
    }
    fn controller_button(button: Button) -> Option<KeyCode> {
        use KeyCode::*;
        Some(match button {
            Button::South => Space,
            Button::North => KeyC,
            Button::West => KeyQ,
            Button::Start => KeyP,
            Button::Back => KeyR,
            Button::RightShoulder => KeyT,
            Button::DPadLeft => Digit1,
            Button::DPadRight => Digit2,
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

pub struct Pad {
    system: sdl3::GamepadSubsystem,
    pump: sdl3::EventPump,
    devices: HashMap<JoystickId, Gamepad>,
    active: Option<JoystickId>,
}

impl Pad {
    pub fn open(sdl: &sdl3::Sdl) -> anyhow::Result<Self> {
        let system = sdl.gamepad()?;
        let pump = sdl.event_pump()?;
        let mut pad = Self {
            system,
            pump,
            devices: HashMap::new(),
            active: None,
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
                    if let Some(key) = Controls::controller_button(button) {
                        actions.push(key);
                    }
                }
                _ => {}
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
            c.horn = pad.button(Button::East);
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
    use KeyCode::*;
    #[test]
    fn mouse_and_camera_never_steer_or_reset_the_bus() {
        let r = Route::vienna();
        let mut game = Game::new(&r, true, true);
        game.bus.speed = 8.;
        let mut c = Controls::default();
        c.press(KeyC, &mut game, &r);
        c.turn(Vec2::new(0.5, -0.1));
        assert!(c.cockpit && c.look.x > 0.);
        assert_eq!(c.read().steer, 0.);
        assert_eq!(game.bus.speed, 8.);
    }
    #[test]
    fn pedals_are_held_and_the_door_button_is_an_impulse() {
        let r = Route::vienna();
        let mut game = Game::new(&r, false, false);
        let mut c = Controls::default();
        c.held.extend([KeyW, KeyA]);
        c.press(Space, &mut game, &r);
        assert!(c.read().door);
        let input = c.read();
        assert!(!input.door && input.throttle > 0.99 && input.steer < -0.99);
        c.press(KeyT, &mut game, &r);
        assert!(game.auto);
        c.press(KeyP, &mut game, &r);
        assert!(c.paused);
    }
    #[test]
    fn controller_has_deadzone_and_analog_pedals() {
        assert_eq!(Controls::controller_button(Button::South), Some(Space));
        assert_eq!(Controls::controller_button(Button::North), Some(KeyC));
        assert_eq!(Controls::axis(Axis::LeftX, 1200), 0.);
        assert!(Controls::axis(Axis::LeftX, -32767) < -0.99);
        assert!((0.4..0.6).contains(&Controls::axis(Axis::TriggerRight, 16384)));
    }
}

#[cfg(test)]
mod xbox;
