// SPDX-License-Identifier: AGPL-3.0-or-later
//! Halt an der zweiten signalgeregelten Kreuzung der Linie.
use oeffi_arcade::{
    drive::{Bus, FRONT_OVERHANG},
    game::{Game, Input},
    route::Route,
};

const LINE: f32 = 366.;
const DT: f32 = 1. / 60.;

#[test]
fn braking_early_late_or_not_at_all_stops_safely_before_red() {
    let route = Route::full();
    for brake_after in [0, 100, usize::MAX] {
        let mut game = Game::new(&route, false, true);
        game.next = 2;
        game.combo = 3;
        game.score = 800;
        let (p, f) = route.frame(LINE - 20.);
        game.bus = Bus::new(p, f.x.atan2(-f.y));
        game.bus.speed = 8.;
        let mut stopped = false;
        for tick in 0..840 {
            let input = Input {
                throttle: 1.,
                brake: f32::from(tick >= brake_after && (game.waiting_at_signal() || tick == 0)),
                ..Input::default()
            };
            game.step(&route, DT, input, &[]);
            assert_eq!(game.boarding(), None);
            assert!(game.contact.is_none());
            assert_eq!((game.combo, game.score), (3, 800));
            let (s, _) = route.project(game.bus.pos);
            if game.waiting_at_signal() {
                let left = LINE - s - FRONT_OVERHANG;
                assert!(left > 0., "Haltelinie um {} m überfahren", -left);
                if game.bus.speed == 0. {
                    if brake_after == 0 {
                        assert!(left > 10., "Die eigene Bremse muss Vorrang haben");
                    } else if brake_after == usize::MAX {
                        assert!(left < 1.6, "Zu früh angehalten, {left} m fehlen");
                    }
                    stopped = true;
                }
            } else if s > LINE {
                break;
            }
        }
        assert!(stopped, "Kein Rot-Halt bei Bremsbeginn {brake_after}");
        assert!(
            route.project(game.bus.pos).0 > LINE,
            "Grün gibt die Fahrt wieder frei"
        );
    }
}

mod support;

#[test]
fn priority_avoids_most_stops_without_release_conflicts() {
    let r = Route::full();
    let mut game = Game::new(&r, false, true);
    let mut last_held = false;
    let mut holds = 0;
    let mut longest = 0;
    let mut duration = 0;
    for _ in 0..(60 * 1250) {
        let input = support::input_for(&game, &r);
        game.step(&r, DT, input, &[]);
        let held = game.assisted_braking() && game.bus.speed == 0.;
        holds += usize::from(held && !last_held);
        duration = if held { duration + 1 } else { 0 };
        longest = longest.max(duration);
        last_held = held;
        if game.finished {
            break;
        }
    }
    assert!(game.finished);
    assert_eq!(game.combo, 37);
    assert!((1..=5).contains(&holds), "Ampelhalte: {holds}");
    assert!(longest < 6 * 60, "Längster Ampelhalt: {longest} Ticks");
}

#[test]
fn selecting_reverse_cannot_disable_red_while_still_rolling_forward() {
    let r = Route::full();
    let mut game = Game::new(&r, false, true);
    game.next = 2;
    let (p, f) = r.frame(LINE - FRONT_OVERHANG - 2.);
    game.bus = Bus::new(p, f.x.atan2(-f.y));
    game.bus.speed = 3.5;
    let mut reverse = Input {
        reverse: true,
        ..Input::default()
    };
    for _ in 0..60 {
        game.step(&r, DT, reverse, &[]);
        assert!(r.project(game.bus.pos).0 + FRONT_OVERHANG < LINE);
    }
    assert!(game.waiting_at_signal());
    assert_eq!(game.bus.speed, 0.);
    reverse.throttle = 1.;
    game.step(&r, DT, reverse, &[]);
    assert!(game.bus.speed < 0.);
}
