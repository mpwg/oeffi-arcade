// SPDX-License-Identifier: AGPL-3.0-or-later
//! Jede NativeActivity hat ihre eigene Ereignisschleife. winit 0.30 lässt
//! nur eine pro Prozess zu, auch wenn Android die Activity neu erstellt.
use super::{Play, Screen, architecture, menu, settings, validate_assets};
use anyhow::{Context, Result};
use glam::Vec2;
use std::time::{Duration, Instant};
use wgpu::rwh::{DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, WindowHandle};
use winit::{
    dpi::PhysicalSize,
    event::TouchPhase,
    keyboard::KeyCode,
    platform::android::activity::{
        AndroidApp, InputStatus, MainEvent, PollEvent, WindowManagerFlags,
        input::{InputEvent, KeyAction, Keycode, MotionAction},
        ndk::native_window::NativeWindow,
    },
};

pub(super) struct Window(NativeWindow);

impl HasDisplayHandle for Window {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        Ok(DisplayHandle::android())
    }
}

impl HasWindowHandle for Window {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        self.0.window_handle()
    }
}

impl Window {
    pub(super) fn inner_size(&self) -> PhysicalSize<u32> {
        PhysicalSize::new(self.0.width().max(0) as u32, self.0.height().max(0) as u32)
    }
}

fn input(play: &mut Play, size: [u32; 2], event: &InputEvent<'_>) -> InputStatus {
    match event {
        InputEvent::MotionEvent(motion) => {
            use MotionAction::*;
            let phase = match motion.action() {
                Down | PointerDown => TouchPhase::Started,
                Up | PointerUp => TouchPhase::Ended,
                Move => TouchPhase::Moved,
                Cancel => {
                    play.cancel_touches();
                    return InputStatus::Handled;
                }
                _ => return InputStatus::Unhandled,
            };
            for (index, finger) in motion.pointers().enumerate() {
                if phase == TouchPhase::Moved || index == motion.pointer_index() {
                    let position = Vec2::new(finger.x(), finger.y());
                    play.touch(size, finger.pointer_id() as u64, position, phase);
                }
            }
        }
        InputEvent::KeyEvent(key) if key.key_code() == Keycode::Back => {
            if key.action() == KeyAction::Down && key.repeat_count() == 0 {
                play.key(KeyCode::Escape);
            }
        }
        _ => return InputStatus::Unhandled,
    }
    InputStatus::Handled
}

pub fn run_android(app: AndroidApp) -> Result<()> {
    oeffi_arcade::assets::init_android(app.asset_manager());
    settings::init_android(app.internal_data_path());
    validate_assets()?;
    architecture::validate()?;
    let mut play = Play::line(false, true);
    if !cfg!(feature = "android-messfahrt") {
        play.start_session();
    }
    #[cfg(feature = "android-messfahrt")]
    let mut drive = super::android_drive::Drive::default();
    app.set_window_flags(
        WindowManagerFlags::KEEP_SCREEN_ON,
        WindowManagerFlags::empty(),
    );

    let mut screen: Option<Screen> = None;
    let mut resumed = false;
    let mut focused = false;
    let mut last = Instant::now();
    let drawable = |screen: &Screen| {
        let size = screen.window.inner_size();
        size.width > 0 && size.height > 0
    };
    while !play.menu.quit {
        let active = resumed && focused && screen.as_ref().is_some_and(drawable);
        let mut input_ready = false;
        let mut init = false;
        app.poll_events(active.then_some(Duration::ZERO), |event| {
            let PollEvent::Main(event) = event else {
                return;
            };
            match event {
                MainEvent::InitWindow { .. } => init = true,
                MainEvent::TerminateWindow { .. } => {
                    // Vor Rückkehr aus dem Callback muss auch die Surface freigegeben sein.
                    screen = None;
                    play.cancel_touches();
                    play.activate(menu::Action::Pause);
                }
                MainEvent::Resume { .. } => resumed = true,
                MainEvent::GainedFocus => focused = true,
                MainEvent::Pause | MainEvent::LostFocus => {
                    if matches!(event, MainEvent::Pause) {
                        resumed = false;
                    } else {
                        focused = false;
                    }
                    play.cancel_touches();
                    play.activate(menu::Action::Pause);
                }
                MainEvent::InputAvailable => input_ready = true,
                MainEvent::Destroy => play.menu.quit = true,
                _ => {}
            }
        });
        if init {
            let window = app.native_window().context("Android-Fenster fehlt")?;
            screen = Some(Screen::from_window(Window(window), &mut play)?);
        }
        if input_ready {
            let mut events = app.input_events_iter()?;
            while events.next(|event| match &screen {
                Some(s) if resumed && focused && !cfg!(feature = "android-messfahrt") => {
                    input(&mut play, s.gfx.size, event)
                }
                _ => InputStatus::Unhandled,
            }) {}
        }
        if resumed
            && focused
            && !play.menu.quit
            && let Some(s) = &mut screen
            && drawable(s)
        {
            #[cfg(feature = "android-messfahrt")]
            {
                anyhow::ensure!(!play.keys.paused, "Messfahrt unterbrochen");
                if drive.advance(&mut play)? {
                    s.observe(&mut play, drive.interval());
                    anyhow::ensure!(s.render(&mut play, false)?, "Messfahrt ohne Bild");
                    if drive.presented(
                        Instant::now(),
                        s.gfx.internal_size(),
                        s.gfx.view_distance(),
                        s.gfx
                            .quality
                            .adaptive_city()
                            .then_some(s.gfx.detail_radius.round() as u32),
                    ) {
                        break;
                    }
                }
            }
            if !cfg!(feature = "android-messfahrt") {
                let now = Instant::now();
                let elapsed = if active {
                    (now - last).as_secs_f32()
                } else {
                    0.
                };
                last = now;
                s.observe(&mut play, elapsed);
                play.tick(elapsed.min(0.08));
                s.render(&mut play, true)?;
            }
        }
    }
    Ok(())
}
