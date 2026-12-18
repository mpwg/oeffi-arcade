// SPDX-License-Identifier: AGPL-3.0-or-later
use crate::{Play, support::input_for};
use winit::keyboard::KeyCode::{KeyA, KeyD, KeyS, KeyW};

// Das Lenkrad und die Pedale kennen auf der Tastatur nur volle Ausschläge.
// Den Rundungsrest zum nächsten Takt mitnehmen, damit z. B. ein Viertel
// Lenkausschlag bei gleichbleibendem Wunsch einen Tastendruck je vier Takte ergibt.
fn pulse(rest: &mut f32, requested: f32) -> f32 {
    *rest += requested;
    let value = rest.round_ties_even().clamp(-1., 1.);
    *rest -= value;
    value
}

#[test]
fn full_line_with_wasd_and_automatic_doors() {
    let mut play = Play::line(false, true);
    let mut pressed = [false; 4];
    let mut steering = 0.;
    let mut drive = 0.;
    for _ in 0..60 * 1250 {
        let aim = input_for(&play.game, &play.route);
        let turn = pulse(&mut steering, aim.steer);
        let pedals = pulse(&mut drive, aim.throttle - aim.brake);
        for (used, (key, down)) in pressed.iter_mut().zip([
            (KeyW, pedals > 0.),
            (KeyS, pedals < 0.),
            (KeyA, turn < 0.),
            (KeyD, turn > 0.),
        ]) {
            if down {
                if !play.keys.held.contains(&key) {
                    play.key(key);
                    play.keys.held.insert(key);
                    *used = true;
                }
            } else {
                play.keys.held.remove(&key);
            }
        }

        let before = play.game.bus.pos;
        play.tick(1. / 60.);
        assert!(!play.keys.pad && play.game.auto);
        assert!(!play.keys.reversing() && play.game.bus.speed >= 0.);
        assert!(
            play.game.contact.is_none(),
            "Kontakt nach {:.1} m bei {before:?}",
            play.game.travel
        );
        assert!(
            play.game.bus.pos.distance(before) < 0.5,
            "Zurückgesetzt bei {before:?}"
        );
        if play.game.finished {
            break;
        }
    }

    assert!(
        play.game.finished,
        "Stecken geblieben nach {:.1} m",
        play.game.travel
    );
    assert_eq!(pressed, [true; 4]);
    assert!((5100.0..5250.0).contains(&play.game.travel));
    assert_eq!(play.game.done, [true; 18]);
    assert_eq!(play.route.bends.len(), 20);
    assert_eq!(play.game.bend_points, 20 * 150);
    assert_eq!(play.game.combo, 37);
}
