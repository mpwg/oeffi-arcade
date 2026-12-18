use crate::{
    Play, Quality,
    settings::{Scale, Settings},
};
use winit::keyboard::KeyCode;

pub const PROFILES: [Quality; 3] = [Quality::Tablet, Quality::Mittel, Quality::Hoch];
pub const SCALES: [Scale; 4] = [Scale::Auto, Scale::Full, Scale::Balanced, Scale::Fast];

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Page {
    #[default]
    Graphics,
    Help,
    Quit,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    Pause,
    Show(Page),
    SetQuality(Quality),
    SetScale(Scale),
    Dlss,
    Fps,
    Continue,
    Cancel,
    Exit,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Row {
    #[default]
    Quality,
    Scale,
    Dlss,
    Fps,
    Continue,
    Quit,
}

#[derive(Default)]
pub struct Menu {
    pub settings: Settings,
    pub page: Page,
    pub row: Row,
    pub hover: Option<Action>,
    pressed: Option<(Option<u64>, Action)>,
    pub quit: bool,
    pub dlss_available: bool,
    pub dlss_active: bool,
    pub internal: [u32; 2],
    pub save_failed: bool,
    pub toast: f32,
    pub fps: Option<u32>,
    seconds: f32,
    frames: u32,
}

fn cycle<T: Copy + PartialEq>(choices: &[T], current: T, forward: bool) -> T {
    let i = choices
        .iter()
        .position(|&x| x == current)
        .unwrap_or_default();
    choices[(i + if forward { 1 } else { choices.len() - 1 }) % choices.len()]
}

impl Menu {
    pub fn read_renderer(&mut self, gfx: &crate::Renderer) {
        self.dlss_available = gfx.dlss_available();
        self.dlss_active = gfx.dlss_active();
        self.internal = gfx.internal_size();
    }
    pub fn quality(&self) -> Quality {
        self.settings.quality.unwrap_or(Quality::Hoch)
    }

    pub fn observe(&mut self, elapsed: f32) {
        self.toast = (self.toast - elapsed).max(0.);
        if elapsed > 0.25 {
            self.reset_meter();
            return;
        }
        self.seconds += elapsed;
        self.frames += 1;
        if self.seconds >= 0.5 {
            self.fps = Some((self.frames as f32 / self.seconds).round() as u32);
            self.seconds = 0.;
            self.frames = 0;
        }
    }

    pub fn reset_meter(&mut self) {
        self.fps = None;
        self.frames = 0;
        self.seconds = 0.;
    }

    fn show(&mut self, page: Page) {
        self.page = page;
        self.row = if page == Page::Graphics {
            Row::Quality
        } else {
            Row::Continue
        };
        self.hover = None;
        self.pressed = None;
    }

    fn move_row(&mut self, forward: bool) {
        let rows = [
            Row::Quality,
            Row::Scale,
            Row::Dlss,
            Row::Fps,
            Row::Continue,
            Row::Quit,
        ];
        loop {
            self.row = cycle(&rows, self.row, forward);
            let visible = match self.row {
                Row::Continue | Row::Quit => true,
                _ if self.page != Page::Graphics => false,
                Row::Scale => !self.settings.dlss,
                Row::Dlss => self.dlss_available || self.settings.dlss,
                _ => true,
            };
            if visible {
                break;
            }
        }
    }

    fn navigate(&mut self, key: KeyCode) -> Option<Action> {
        use KeyCode::*;
        self.hover = None;
        match key {
            Escape if self.page == Page::Quit => Some(Action::Cancel),
            Escape | KeyP => Some(Action::Continue),
            Tab if self.page != Page::Quit => Some(Action::Show(if self.page == Page::Graphics {
                Page::Help
            } else {
                Page::Graphics
            })),
            ArrowUp | ArrowDown => {
                self.move_row(key == ArrowDown);
                None
            }
            ArrowLeft | ArrowRight | Enter | Space => {
                let forward = key != ArrowLeft;
                let select = matches!(key, Enter | Space);
                match self.row {
                    Row::Quality => Some(Action::SetQuality(cycle(
                        &PROFILES,
                        self.quality(),
                        forward,
                    ))),
                    Row::Scale => Some(Action::SetScale(cycle(
                        &SCALES,
                        self.settings.scale,
                        forward,
                    ))),
                    Row::Dlss => Some(Action::Dlss),
                    Row::Fps => Some(Action::Fps),
                    _ if !select => {
                        self.row = if self.row == Row::Quit {
                            Row::Continue
                        } else {
                            Row::Quit
                        };
                        None
                    }
                    Row::Quit if self.page == Page::Quit => Some(Action::Exit),
                    Row::Continue if self.page == Page::Quit => Some(Action::Cancel),
                    Row::Continue => Some(Action::Continue),
                    Row::Quit => Some(Action::Show(Page::Quit)),
                }
            }
            _ => None,
        }
    }
}

impl Play {
    pub fn pointer(
        &mut self,
        size: [u32; 2],
        id: Option<u64>,
        position: glam::Vec2,
        pressed: bool,
    ) -> bool {
        let current = crate::hud::hit(self, size, position);
        if pressed {
            if self.menu.pressed.is_none() {
                self.menu.pressed = current.map(|action| (id, action));
            }
        } else if let Some((source, action)) = self.menu.pressed
            && source == id
        {
            self.menu.pressed = None;
            if Some(action) == current {
                self.keys.pad = false;
                self.activate(action);
            }
            return true;
        }
        self.keys.paused || current.is_some()
    }

    pub fn cancel_pointer(&mut self) {
        self.menu.hover = None;
        self.menu.pressed = None;
    }

    pub fn activate(&mut self, action: Action) {
        use Action::*;
        let m = &mut self.menu;
        match action {
            Pause | Continue => {
                if self.keys.paused == (action == Pause) {
                    return;
                }
                self.keys.press(KeyCode::KeyP, &mut self.game, &self.route);
                m.show(Page::Graphics);
                m.toast = 0.;
            }
            Show(page) => m.show(page),
            Cancel => {
                m.show(Page::Graphics);
                m.row = Row::Quit;
            }
            Exit => m.quit = true,
            SetQuality(q) => {
                m.row = Row::Quality;
                m.settings.quality = Some(q);
                m.settings.dlss &= q == Quality::Hoch;
                if !self.keys.paused {
                    m.toast = 2.;
                }
            }
            SetScale(s) if !m.settings.dlss => {
                m.row = Row::Scale;
                m.settings.scale = s;
            }
            Dlss if m.dlss_available || m.settings.dlss => {
                m.settings.dlss = !m.settings.dlss;
                if m.settings.dlss {
                    m.settings.quality = Some(Quality::Hoch);
                }
                m.row = Row::Dlss;
            }
            Fps => {
                m.row = Row::Fps;
                m.settings.fps = !m.settings.fps;
            }
            _ => {}
        }
    }

    pub fn menu_key(&mut self, key: KeyCode) -> bool {
        use KeyCode::*;
        if key == F3 && self.menu.page == Page::Graphics {
            self.activate(Action::SetQuality(cycle(
                &PROFILES,
                self.menu.quality(),
                true,
            )));
        } else if self.keys.paused {
            if matches!(key, KeyC | KeyM | KeyT) && self.menu.page != Page::Quit {
                return false;
            }
            if let Some(action) = self.menu.navigate(key) {
                self.activate(action);
            }
        } else if matches!(key, KeyP | Escape) {
            self.activate(Action::Pause);
        } else {
            return false;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use crate::{Play, Quality, settings::Scale};
    use winit::keyboard::KeyCode::*;

    #[test]
    fn a_tap_requires_the_same_pointer_and_the_same_visible_button() {
        let mut p = Play::new(false, true);
        let at = |x, y| glam::vec2(x, y);
        let tap = |p: &mut Play, id, pt, pressed| p.pointer([1280, 720], id, pt, pressed);
        tap(&mut p, None, at(1040., 59.), true);
        tap(&mut p, None, at(1040., 59.), false);
        assert!(p.keys.paused);
        let tablet = at(866., 210.);
        tap(&mut p, Some(1), tablet, true);
        tap(&mut p, Some(2), tablet, false);
        assert_eq!(p.menu.quality(), Quality::Hoch);
        tap(&mut p, Some(1), at(992., 210.), false);
        assert_eq!(p.menu.quality(), Quality::Hoch);
        tap(&mut p, Some(1), tablet, true);
        tap(&mut p, Some(1), tablet, false);
        assert_eq!(p.menu.quality(), Quality::Tablet);
        assert!(p.keys.paused);
    }

    #[test]
    fn fps_counter_reports_presented_frames_and_ignores_background_breaks() {
        let mut m = super::Menu::default();
        for _ in 0..31 {
            m.observe(1. / 60.);
        }
        assert_eq!(m.fps, Some(60));
        m.observe(2.);
        assert_eq!(m.fps, None);
        for _ in 0..16 {
            m.observe(1. / 30.);
        }
        assert_eq!(m.fps, Some(30));
    }

    #[test]
    fn arrows_and_enter_change_the_picture_without_restarting_the_trip() {
        let mut p = Play::new(true, false);
        p.game.bus.speed = 6.;
        p.game.score = 210;
        p.tick(0.05);
        let stopped = (p.time, p.game.bus.pos, p.game.score);
        p.key(KeyP);
        p.key(ArrowLeft);
        assert_eq!(p.menu.quality(), Quality::Mittel);
        p.key(ArrowLeft);
        assert_eq!(p.menu.quality(), Quality::Tablet);
        p.key(ArrowDown);
        p.key(ArrowRight);
        assert_eq!(p.menu.settings.scale, Scale::Full);
        p.key(ArrowDown);
        p.key(Enter);
        assert!(p.menu.settings.fps, "Ohne DLSS direkt zur FPS-Anzeige");
        p.tick(0.05);
        assert!(p.keys.paused && p.game.practice && !p.game.auto);
        assert_eq!((p.time, p.game.bus.pos, p.game.score), stopped);
        p.key(Escape);
        p.tick(0.05);
        assert!(!p.keys.paused && p.time > stopped.0);
        assert_eq!(p.menu.quality(), Quality::Tablet);
    }

    #[test]
    fn quick_switch_works_while_driving_and_never_leaves_dlss_on_in_light_profiles() {
        let mut p = Play::new(false, true);
        p.menu.dlss_available = true;
        p.key(F3);
        assert_eq!(p.menu.quality(), Quality::Tablet);
        assert!(!p.keys.paused);
        p.key(KeyP);
        p.key(ArrowDown);
        p.key(ArrowDown);
        p.key(Enter);
        assert!(p.menu.settings.dlss);
        assert_eq!(p.menu.quality(), Quality::Hoch);
        p.key(KeyP);
        p.key(F3);
        assert!(!p.menu.settings.dlss && !p.keys.paused);
        assert_eq!(p.menu.quality(), Quality::Tablet);
        p.key(F3);
        assert_eq!(p.menu.quality(), Quality::Mittel);
    }

    #[test]
    fn help_and_quit_require_explicit_navigation() {
        let mut p = Play::new(true, true);
        p.key(Escape);
        p.key(Tab);
        assert_eq!(p.menu.page, super::Page::Help);
        p.key(Tab);
        p.key(ArrowUp);
        p.key(Enter);
        assert_eq!(p.menu.page, super::Page::Quit);
        assert!(!p.menu.quit);
        p.key(Escape);
        assert!(p.keys.paused && !p.menu.quit);
        p.key(Enter);
        p.key(ArrowRight);
        p.key(Enter);
        assert!(p.menu.quit);
    }
}
