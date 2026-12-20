// SPDX-License-Identifier: AGPL-3.0-or-later
mod details;
pub use details::{Choice, Field};

use super::{
    Play, Quality,
    settings::{Scale, Settings},
};
use oeffi_arcade::drive::BusType;
use winit::keyboard::KeyCode;
pub const BUSES: [BusType; 2] = [BusType::Articulated, BusType::Solo];

#[cfg(target_os = "macos")]
pub const PROFILES: [Quality; 4] = [
    Quality::Tablet,
    Quality::Mittel,
    Quality::Hoch,
    Quality::Ultra,
];
#[cfg(not(target_os = "macos"))]
pub const PROFILES: [Quality; 3] = [Quality::Tablet, Quality::Mittel, Quality::Hoch];
pub const SCALES: [Scale; 4] = [Scale::Auto, Scale::Full, Scale::Balanced, Scale::Fast];

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Line {
    #[default]
    Hauptbahnhof,
    Essling,
}

pub const LINES: [Line; 2] = [Line::Hauptbahnhof, Line::Essling];

impl Line {
    pub fn current(route: &oeffi_arcade::route::Route) -> Self {
        if route.aspern {
            Self::Essling
        } else {
            Self::Hauptbahnhof
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Page {
    #[default]
    Fleet,
    Graphics,
    Details,
    Help,
    Quit,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    Pause,
    Show(Page),
    SetBus(BusType),
    SelectLine(Line),
    StartTrip,
    SetQuality(Quality),
    SetScale(Scale),
    Detail(Choice),
    ResetDetails,
    Dlss,
    Fps,
    SteeringAssist,
    BrakeAssist,
    Continue,
    Cancel,
    Exit,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Row {
    #[default]
    Bus,
    Line,
    Start,
    Quality,
    Detail(Field),
    ResetDetails,
    Scale,
    Dlss,
    Fps,
    SteeringAssist,
    BrakeAssist,
    Continue,
    Quit,
}

#[derive(Default)]
pub struct Menu {
    pub settings: Settings,
    pub page: Page,
    pub selected_line: Line,
    pub row: Row,
    pub hover: Option<Action>,
    pressed: Option<(Option<u64>, Action)>,
    pub quit: bool,
    pub dlss_available: bool,
    pub dlss_active: bool,
    pub metalfx: bool,
    pub rays: bool,
    pub internal: [u32; 2],
    pub active: Option<super::render::Effects>,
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
    pub fn read_renderer(&mut self, gfx: &super::Renderer) {
        self.dlss_available = gfx.dlss_available();
        self.dlss_active = gfx.dlss_active();
        self.metalfx = cfg!(target_os = "macos") && gfx.temporal_active();
        self.rays = gfx.tracing();
        self.internal = gfx.internal_size();
        self.active = Some(gfx.effects);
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
        self.row = match page {
            Page::Graphics => Row::Quality,
            Page::Fleet => Row::Bus,
            Page::Details => Row::Detail(Field::Shadow),
            _ => Row::Continue,
        };
        self.hover = None;
        self.pressed = None;
    }

    fn move_row(&mut self, forward: bool) {
        let rows: &[Row] = match self.page {
            Page::Fleet => &[
                Row::Bus,
                Row::Line,
                Row::Start,
                Row::SteeringAssist,
                Row::BrakeAssist,
                Row::Continue,
                Row::Quit,
            ],
            Page::Graphics => &[
                Row::Quality,
                Row::Scale,
                Row::Dlss,
                Row::Fps,
                Row::Continue,
                Row::Quit,
            ],
            Page::Details => &[
                Row::Detail(Field::Shadow),
                Row::Detail(Field::Mirror),
                Row::Detail(Field::Edges),
                Row::Detail(Field::Range),
                Row::Detail(Field::Relief),
                Row::Detail(Field::Particles),
                Row::Detail(Field::Models),
                Row::ResetDetails,
                Row::Continue,
                Row::Quit,
            ],
            _ => &[Row::Continue, Row::Quit],
        };
        loop {
            self.row = cycle(rows, self.row, forward);
            let visible = match self.row {
                Row::Detail(f) => f.visible(self.quality()) && f.enabled(self.settings.dlss),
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
            Tab if self.page != Page::Quit => Some(Action::Show(cycle(
                &[Page::Fleet, Page::Graphics, Page::Details, Page::Help],
                self.page,
                true,
            ))),
            ArrowUp | ArrowDown => {
                self.move_row(key == ArrowDown);
                None
            }
            ArrowLeft | ArrowRight | Enter | Space => {
                let forward = key != ArrowLeft;
                let select = matches!(key, Enter | Space);
                match self.row {
                    Row::Line => Some(Action::SelectLine(cycle(
                        &LINES,
                        self.selected_line,
                        forward,
                    ))),
                    Row::Start => select.then_some(Action::StartTrip),
                    Row::Bus => Some(Action::SetBus(cycle(&BUSES, self.settings.bus, forward))),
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
                    Row::SteeringAssist => Some(Action::SteeringAssist),
                    Row::BrakeAssist => Some(Action::BrakeAssist),
                    Row::Detail(f) => {
                        let choices = f.choices();
                        let current = choices[f.selected(self.settings.details).index()];
                        Some(Action::Detail(cycle(choices, current, forward).0))
                    }
                    Row::ResetDetails => select.then_some(Action::ResetDetails),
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
        let current = super::hud::hit(self, size, position);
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
                m.show(Page::Fleet);
                m.selected_line = Line::current(&self.route);
                m.toast = 0.;
                #[cfg(any(target_os = "android", test))]
                self.cancel_touches();
            }
            Show(page) => m.show(page),
            Cancel => {
                m.show(Page::Fleet);
                m.row = Row::Quit;
            }
            Exit => m.quit = true,
            Detail(choice) if choice.field().enabled(m.settings.dlss) => {
                choice.apply(&mut m.settings.details);
                m.row = Row::Detail(choice.field());
            }
            ResetDetails => {
                m.settings.details = Default::default();
                m.row = Row::Detail(Field::Shadow);
            }
            SteeringAssist => {
                m.row = Row::SteeringAssist;
                m.settings.steering_assist = !m.settings.steering_assist;
            }
            BrakeAssist => {
                m.row = Row::BrakeAssist;
                m.settings.brake_assist = !m.settings.brake_assist;
            }
            SelectLine(line) => {
                m.row = Row::Line;
                m.selected_line = line;
            }
            StartTrip => {
                if m.selected_line != Line::current(&self.route) {
                    use oeffi_arcade::route::Route;
                    self.route = match m.selected_line {
                        Line::Hauptbahnhof => Route::full(),
                        Line::Essling => Route::aspern().expect("98A"),
                    };
                    self.route_changed = true;
                }
                self.keys.paused = false;
                m.show(Page::Fleet);
                self.key(KeyCode::Digit2);
            }
            SetBus(kind) => {
                m.row = Row::Bus;
                m.settings.bus = kind;
                if self.game.travel == 0. {
                    self.game.bus.kind = kind;
                }
            }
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
        if key == F3
            && (!self.keys.paused || matches!(self.menu.page, Page::Graphics | Page::Details))
        {
            let row = self.menu.row;
            self.activate(Action::SetQuality(cycle(
                &PROFILES,
                self.menu.quality(),
                true,
            )));
            if self.menu.page == Page::Details {
                self.menu.row = match row {
                    Row::Detail(f) if !f.visible(self.menu.quality()) => Row::Detail(Field::Shadow),
                    _ => row,
                };
            }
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
    fn independent_choices_survive_the_quick_switch_and_reset_separately() {
        use crate::render::{Details, Distance, Reflections, Shadows};
        let mut p = Play::new(false, true);
        for key in [
            KeyP, Tab, Tab, ArrowRight, ArrowDown, ArrowLeft, ArrowDown, ArrowLeft, ArrowDown,
            Enter,
        ] {
            p.key(key);
        }
        let mut wanted = Details {
            shadows: Some(Shadows::Off),
            reflections: Some(Reflections::Full),
            msaa: Some(true),
            distance: Some(Distance::M80),
            ..Default::default()
        };
        assert_eq!(p.menu.settings.details, wanted);
        p.key(Escape);
        #[cfg(target_os = "macos")]
        p.key(F3);
        for key in [F3, KeyP, Tab, Tab, ArrowLeft] {
            p.key(key);
        }
        wanted.shadows = None;
        assert_eq!(p.menu.settings.details, wanted);
        assert_eq!(p.menu.quality(), Quality::Tablet);
        for key in [ArrowDown, ArrowDown, ArrowDown, ArrowDown, Enter] {
            p.key(key);
        }
        assert_eq!(p.menu.settings.details, Details::default());
        assert_eq!(p.menu.quality(), Quality::Tablet);
        assert!(p.keys.paused);
    }

    #[test]
    fn dlss_skips_msaa_without_destroying_its_setting() {
        let mut p = Play::new(false, true);
        p.menu.settings.details.msaa = Some(false);
        p.menu.settings.dlss = true;
        for key in [KeyP, Tab, Tab, ArrowDown, ArrowDown, ArrowRight] {
            p.key(key);
        }
        assert_eq!(
            p.menu.settings.details.distance,
            Some(crate::render::Distance::M80)
        );
        assert_eq!(p.menu.settings.details.msaa, Some(false));
    }

    #[test]
    fn touch_targets_on_details_only_affect_their_own_row() {
        let mut p = Play::new(false, true);
        p.key(KeyP);
        let mut tap = |x, y| {
            for pressed in [true, false] {
                p.pointer([1280, 720], Some(0), glam::vec2(x, y), pressed);
            }
        };
        tap(1080., 118.);
        tap(944., 210.);
        tap(1200., 295.);
        tap(1150., 380.);
        tap(945., 469.);
        let fx = p.menu.settings.details.resolve(p.menu.quality());
        assert_eq!(
            (fx.shadow, fx.mirror, fx.samples, fx.distance),
            (0, 1, 4, 80)
        );
        assert_eq!(p.menu.quality(), Quality::Hoch);
        assert!(!p.menu.settings.fps && !p.menu.settings.dlss);
    }

    #[test]
    fn a_tap_requires_the_same_pointer_and_the_same_visible_button() {
        let mut p = Play::new(false, true);
        let at = |x, y| glam::vec2(x, y);
        let tap = |p: &mut Play, id, pt, pressed| p.pointer([1280, 720], id, pt, pressed);
        tap(&mut p, None, at(1040., 59.), true);
        tap(&mut p, None, at(1040., 59.), false);
        assert!(p.keys.paused);
        p.key(Tab);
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
        p.key(Tab);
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
        #[cfg(target_os = "macos")]
        {
            assert_eq!(p.menu.quality(), Quality::Ultra);
            p.key(F3);
        }
        assert_eq!(p.menu.quality(), Quality::Tablet);
        assert!(!p.keys.paused);
        p.key(KeyP);
        p.key(Tab);
        p.key(ArrowDown);
        p.key(ArrowDown);
        p.key(Enter);
        assert!(p.menu.settings.dlss);
        assert_eq!(p.menu.quality(), Quality::Hoch);
        p.key(KeyP);
        p.key(F3);
        #[cfg(target_os = "macos")]
        p.key(F3);
        assert!(!p.menu.settings.dlss && !p.keys.paused);
        assert_eq!(p.menu.quality(), Quality::Tablet);
        p.key(F3);
        assert_eq!(p.menu.quality(), Quality::Mittel);
    }

    #[test]
    fn vehicle_choice_is_immediate_at_spawn_and_deferred_on_the_road() {
        use super::BusType::*;
        let mut p = Play::new(false, true);
        for key in [KeyP, ArrowRight] {
            p.key(key);
        }
        assert_eq!(p.game.bus.kind, Solo);
        p.key(Escape);
        p.game.travel = 10.;
        for key in [KeyP, ArrowLeft, Escape] {
            p.key(key);
        }
        assert_eq!(p.menu.settings.bus, Articulated);
        assert_eq!(p.game.bus.kind, Solo);
        assert_eq!(p.game.travel, 10.);
        p.key(KeyR);
        assert_eq!(p.game.bus.kind, Articulated);
        p.key(KeyP);

        for pressed in [true, false] {
            p.pointer([1280, 720], Some(1), glam::vec2(1140., 210.), pressed);
        }
        assert_eq!(p.game.bus.kind, Solo);
        for key in [Escape, Digit1, Digit2, KeyR] {
            p.key(key);
            assert_eq!(p.game.bus.kind, Solo);
        }
    }

    #[test]
    fn resume_preserves_the_trip_and_start_applies_the_bus_on_the_same_line() {
        let mut p = Play::line(false, true);
        p.game.travel = 42.;
        for key in [KeyP, ArrowRight, ArrowDown, ArrowRight, Escape] {
            p.key(key);
        }
        assert_eq!(p.game.travel, 42.);
        assert_eq!(p.game.bus.kind, super::BusType::Articulated);
        assert_eq!(p.route.line(), "13A");
        for key in [KeyP, ArrowDown, ArrowDown, Enter] {
            p.key(key);
        }
        assert!(!p.keys.paused && !p.route_changed);
        assert_eq!(p.game.travel, 0.);
        assert_eq!(p.game.bus.kind, super::BusType::Solo);
        assert_eq!(p.route.line(), "13A");
    }

    #[test]
    fn switch_lines_from_fleet_and_restart_on_the_selected_map() {
        let mut p = Play::line(false, true);
        for line in ["98A", "13A"] {
            for key in [Escape, ArrowDown, ArrowRight, ArrowDown, Enter] {
                p.key(key);
            }
            assert_eq!(p.route.line(), line);
            assert!(p.route_changed && !p.keys.paused && !p.game.practice);
            assert_eq!(p.game.next, 0);
            assert_eq!(p.game.done.len(), p.route.names.len());
            p.key(Digit1);
            assert_eq!(p.game.next, p.route.practice_start() + 1);
            p.key(Digit2);
            assert_eq!(p.route.line(), line);
        }
    }

    #[test]
    fn help_and_quit_require_explicit_navigation() {
        let mut p = Play::new(true, true);
        p.key(Escape);
        assert_eq!(p.menu.page, super::Page::Fleet);
        p.key(Tab);
        p.key(Tab);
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

#[cfg(all(test, target_os = "macos"))]
#[test]
fn ultra_controls_preserve_manual_choices_across_profiles() {
    let mut play = Play::new(false, true);
    play.activate(Action::SetQuality(Quality::Ultra));
    play.key(KeyCode::KeyP);
    play.key(KeyCode::Tab);
    play.key(KeyCode::Tab);
    for _ in 0..4 {
        play.key(KeyCode::ArrowDown);
    }
    for field in [Field::Relief, Field::Particles, Field::Models] {
        assert_eq!(play.menu.row, Row::Detail(field));
        play.key(KeyCode::ArrowRight);
        assert_eq!(field.selected(play.menu.settings.details).index(), 1);
        play.key(KeyCode::ArrowDown);
    }
    let json = serde_json::to_string(&play.menu.settings).unwrap();
    let saved: Settings = serde_json::from_str(&json).unwrap();
    assert_eq!(saved, play.menu.settings);
    play.key(KeyCode::F3);
    assert_eq!(play.menu.quality(), Quality::Tablet);
    assert_eq!(play.menu.settings.details, saved.details);
    play.key(KeyCode::Enter);
    assert_eq!(play.menu.settings.details, Default::default());
}
