// SPDX-License-Identifier: AGPL-3.0-or-later
//! Ein virtuelles Gamepad fährt die ganze Linie über den SDL-Ereignispfad ab.
use super::*;
use crate::{
    render::{self, Renderer},
    world,
};

fn check_menu_buttons(
    pad: &mut Pad,
    device: &sdl3::joystick::Joystick,
    other: &sdl3::joystick::Joystick,
) -> anyhow::Result<()> {
    use KeyCode::*;
    let button = |b: Button, down| device.set_virtual_button(b.to_ll().0 as u32, down);
    let mut keys = Controls::default();
    button(Button::LeftShoulder, true)?;
    assert_eq!(pad.update(&mut keys, 0.), [F3]);
    button(Button::LeftShoulder, false)?;
    // Beim Öffnen und Schließen des Menüs darf das Steuerkreuz die Fahrt nicht neu starten.
    button(Button::Start, true)?;
    button(Button::DPadLeft, true)?;
    assert_eq!(pad.update(&mut keys, 0.), [KeyP, ArrowLeft]);
    button(Button::Start, false)?;
    button(Button::DPadLeft, false)?;
    keys.paused = true;
    assert!(pad.update(&mut keys, 0.).is_empty());
    for (b, expected) in [
        (Button::DPadLeft, Some(ArrowLeft)),
        (Button::DPadRight, Some(ArrowRight)),
        (Button::DPadUp, Some(ArrowUp)),
        (Button::DPadDown, Some(ArrowDown)),
        (Button::South, Some(Enter)),
        (Button::RightShoulder, Some(Tab)),
        (Button::North, Some(KeyC)),
        (Button::Start, Some(KeyP)),
        (Button::West, None),
        (Button::Back, None),
        (Button::LeftShoulder, None),
    ] {
        button(b, true)?;
        assert_eq!(pad.update(&mut keys, 0.), expected.as_slice(), "{b:?}");
        button(b, false)?;
        assert!(pad.update(&mut keys, 0.).is_empty());
    }
    button(Button::Start, true)?;
    button(Button::DPadRight, true)?;
    button(Button::Back, true)?;
    assert_eq!(pad.update(&mut keys, 0.), [KeyP]);
    button(Button::Start, false)?;
    button(Button::DPadRight, false)?;
    button(Button::Back, false)?;
    assert!(pad.update(&mut keys, 0.).is_empty());

    // Nach dem Verlassen des Menüs erst bei erneutem Drücken von B hupen.
    button(Button::East, true)?;
    assert_eq!(pad.update(&mut keys, 0.), [Escape]);
    assert!(!keys.horn);
    keys.paused = false;
    assert!(pad.update(&mut keys, 0.).is_empty());
    assert!(!keys.horn);
    // Auch nach einem Gerätewechsel bleibt das noch gehaltene B eine Menütaste.
    other.set_virtual_button(Button::North.to_ll().0 as u32, true)?;
    assert_eq!(pad.update(&mut keys, 0.), [KeyC]);
    other.set_virtual_button(Button::North.to_ll().0 as u32, false)?;
    button(Button::North, true)?;
    assert_eq!(pad.update(&mut keys, 0.), [KeyC]);
    assert!(!keys.horn);
    button(Button::North, false)?;
    button(Button::East, false)?;
    assert!(pad.update(&mut keys, 0.).is_empty());
    button(Button::East, true)?;
    assert!(pad.update(&mut keys, 0.).is_empty());
    assert!(keys.horn);
    button(Button::East, false)?;
    assert!(pad.update(&mut keys, 0.).is_empty());
    assert!(!keys.horn);
    Ok(())
}

#[test]
fn xbox_drives_all_stops_then_restarts_and_disconnects() -> anyhow::Result<()> {
    use sdl3::joystick::{JoystickType, VirtualJoystickDescription};
    let sdl = sdl3::init()?;
    let joysticks = sdl.joystick()?;
    let desc = || {
        VirtualJoystickDescription::new()
            .joystick_type(JoystickType::Gamepad)
            .with_axes([
                Axis::LeftX,
                Axis::LeftY,
                Axis::RightX,
                Axis::RightY,
                Axis::TriggerLeft,
                Axis::TriggerRight,
            ])
            .with_buttons([
                Button::South,
                Button::East,
                Button::West,
                Button::North,
                Button::Back,
                Button::Guide,
                Button::Start,
                Button::LeftStick,
                Button::RightStick,
                Button::LeftShoulder,
                Button::RightShoulder,
                Button::DPadUp,
                Button::DPadDown,
                Button::DPadLeft,
                Button::DPadRight,
            ])
    };
    let other = joysticks.attach_virtual_joystick(desc().name("Zweites Gamepad"))?;
    let mut pad = Pad::open(&sdl)?;
    let xbox = joysticks.attach_virtual_joystick(desc().name("Xbox-Testgerät"))?;
    let device = joysticks.open(xbox.id())?;
    let axis = |a: Axis, v| device.set_virtual_axis(a.to_ll().0 as u32, v);
    let button = |b: Button, down| device.set_virtual_button(b.to_ll().0 as u32, down);
    let dt = 1. / 60.;
    let mut play = crate::Play::line(false, true);
    axis(Axis::TriggerLeft, i16::MIN)?;
    axis(Axis::TriggerRight, i16::MIN)?;
    play.frame(Some(&mut pad), dt);
    assert!(play.keys.pad, "Xbox-Hinweise direkt nach dem Verbinden");
    check_menu_buttons(&mut pad, &device, &joysticks.open(other.id())?)?;
    button(Button::DPadLeft, true)?;
    axis(Axis::TriggerRight, i16::MAX)?;
    play.frame(Some(&mut pad), dt);
    assert!(play.game.practice && play.throttle > 0.99);
    button(Button::DPadLeft, false)?;
    axis(Axis::TriggerRight, i16::MIN)?;
    button(Button::DPadRight, true)?;
    button(Button::RightShoulder, true)?;
    button(Button::North, true)?;
    play.frame(Some(&mut pad), dt);
    assert!(!play.game.practice && !play.game.auto && play.keys.cockpit);
    button(Button::RightShoulder, false)?;
    button(Button::DPadRight, false)?;
    let raw = |v: f32, dead: f32| {
        if v == 0. {
            0.
        } else {
            v.signum() * dead + v * (1. - dead)
        }
    };
    let trigger = |v| (raw(v, 0.025) * 65535. - 32768.) as i16;
    let mut shot = 0;
    let mut captures = std::env::var_os("OEFFI_CAPTURE_DIR").map(|dir| {
        let gfx = Renderer::new(
            &render::instance(),
            None,
            [1280, 720],
            &world::city(&play.route),
        )
        .unwrap();
        (gfx, std::path::PathBuf::from(dir))
    });
    let after_stop = play.route.at[play.route.practice_start()];
    let left = play.route.bends.partition_point(|&s| s <= after_stop);
    let moments = [
        ("einstieg", 0.),
        ("links", play.route.bends[left] + 7.),
        ("rechts", play.route.bends[left + 1] + 8.),
        ("ziel", *play.route.at.last().unwrap() + 2.),
    ];

    for n in 0..60 * 1250 {
        // Nach dem Blick im Cockpit mit Y zurück zur Verfolgerkamera.
        button(Button::North, n == 60)?;
        let cmd = crate::support::input_for(&play.game, &play.route);
        axis(Axis::LeftX, (raw(cmd.steer, 0.14) * 32767.) as i16)?;
        axis(Axis::TriggerRight, trigger(cmd.throttle))?;
        axis(Axis::TriggerLeft, trigger(cmd.brake))?;
        button(Button::South, cmd.door)?;
        play.frame(Some(&mut pad), dt);
        assert!(play.game.contact.is_none());
        let (s, _) = play.route.project(play.game.bus.pos);
        if let Some((gfx, dir)) = &mut captures
            && let Some(&(name, dist)) = moments.get(shot)
            && ((s >= dist && play.time > 1.8) || play.game.finished)
        {
            let t = gfx.canvas();
            let enc = play.draw(gfx, &t.create_view(&Default::default()));
            gfx.save(enc, &t, dir.join(format!("{name}.png")).to_str().unwrap())
                .unwrap();
            shot += 1;
        }

        if play.game.finished {
            break;
        }
    }
    assert!(play.game.finished && play.game.done == [true; 18]);
    assert_eq!(play.game.combo, 37);
    assert!(!play.keys.cockpit);
    if captures.is_some() {
        assert_eq!(shot, moments.len());
    }
    button(Button::Back, true)?;
    // Im Hintergrund gedrückte Tasten dürfen keinen Neustart auslösen.
    pad.pump.pump_events();
    pad.restore_focus(&mut play.keys);
    button(Button::Back, false)?;
    play.frame(Some(&mut pad), dt);
    assert!(play.game.finished);
    button(Button::Back, true)?;
    play.frame(Some(&mut pad), dt);
    assert_eq!(play.game.next, 0);
    assert_eq!(play.game.score, 0);

    // Nach dem Wechsel zur Kurvenprobe direkt mit LT rangieren und mit RT losfahren.
    button(Button::DPadLeft, true)?;
    play.frame(Some(&mut pad), dt);
    button(Button::DPadLeft, false)?;
    axis(Axis::TriggerLeft, trigger(0.5))?;
    for _ in 0..70 {
        play.frame(Some(&mut pad), dt);
    }
    assert!(play.game.bus.speed < -0.6 && !play.brake);
    assert!(play.keys.reversing() && !play.keys.reverse);
    assert!((play.throttle - 0.5).abs() < 0.01);
    axis(Axis::TriggerLeft, i16::MIN)?;
    axis(Axis::TriggerRight, i16::MAX)?;
    for _ in 0..24 {
        play.frame(Some(&mut pad), dt);
    }
    assert!(play.game.bus.speed > 0. && !play.keys.reversing());
    axis(Axis::TriggerRight, i16::MIN)?;

    button(Button::Start, true)?;
    play.frame(Some(&mut pad), dt);
    assert!(play.keys.paused);
    button(Button::Start, false)?;
    play.frame(Some(&mut pad), dt);
    let before = (play.game.travel, play.game.bus.pos, play.time);
    for b in [
        Button::DPadRight,
        Button::DPadDown,
        Button::DPadRight,
        Button::DPadRight,
        Button::DPadRight,
        Button::RightShoulder,
        Button::DPadLeft,
        Button::DPadDown,
        Button::South,
        Button::RightShoulder,
        Button::DPadRight,
        Button::DPadDown,
        Button::DPadLeft,
        Button::DPadDown,
        Button::DPadLeft,
        Button::DPadDown,
        Button::South,
    ] {
        button(b, true)?;
        play.frame(Some(&mut pad), dt);
        button(b, false)?;
        play.frame(Some(&mut pad), dt);
    }
    assert_eq!((play.game.travel, play.game.bus.pos, play.time), before);
    assert_eq!(play.menu.selected_line, crate::menu::Line::Seestadt);
    assert_eq!(play.menu.settings.bus, oeffi_arcade::drive::BusType::Solo);
    assert_eq!(play.menu.quality(), render::Quality::Mittel);
    assert_eq!(play.menu.settings.scale, crate::settings::Scale::Full);
    let effects = play.menu.settings.details.resolve(play.menu.quality());
    assert_eq!(
        (
            effects.shadow,
            effects.mirror,
            effects.samples,
            effects.distance
        ),
        (0, 1, 4, 80)
    );
    assert!(play.keys.paused && play.game.practice);
    button(Button::Start, true)?;
    button(Button::West, true)?;
    button(Button::East, true)?;
    axis(Axis::RightX, i16::MAX)?;
    play.frame(Some(&mut pad), dt);
    assert!(!play.keys.paused && play.keys.reverse && play.keys.horn && play.keys.look.x > 0.);
    drop(xbox);
    play.frame(Some(&mut pad), dt);
    assert!(play.keys.paused && !play.keys.horn && play.keys.look == Vec2::ZERO);
    let reconnected = joysticks.attach_virtual_joystick(desc().name("Xbox-Testgerät"))?;
    let again = joysticks.open(reconnected.id())?;
    play.frame(Some(&mut pad), dt);
    assert!(play.keys.pad && play.keys.paused);
    again.set_virtual_button(Button::Start.to_ll().0 as u32, true)?;
    play.frame(Some(&mut pad), dt);
    assert!(!play.keys.paused);
    Ok(())
}
