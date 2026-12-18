//! Die Probefahrt verwendet ausschließlich die normalen Pedal-, Lenk- und Türbefehle.
use oeffi_arcade::{
    game::{Game, Input},
    life,
    route::Route,
};

fn input_for(game: &Game, route: &Route) -> Input {
    let bus = &game.bus;
    let (s, _) = route.project(bus.pos);
    let distance = route.at[game.next] - s;
    let speed = if route.bends.iter().any(|b| (s - b).abs() < 30.) {
        3.8_f32
    } else {
        8.0
    };
    let target = speed.min((3.5 * (distance - 0.3).max(0.)).sqrt());
    let throttle = (target - bus.speed).clamp(0., 1.);
    let brake = (bus.speed - target).clamp(0., 1.);
    let door = !game.auto
        && match game.boarding() {
            None => distance.abs() < 1. && bus.speed < 0.1,
            Some(progress) => progress >= 1. && game.door == 1.,
        };
    // Vier Meter voraus zielen. Zur Kaunitzgasse weiter links ausholen,
    // sonst streift der Nachläufer den rechten Gehsteig.
    let (p, forward) = route.frame(s + 4.0);
    let bend = (s - route.bends[1]).abs();
    let swing = 0.90 * ((8.0 - bend) / 7.0).clamp(0., 1.);
    let aim = p - forward.perp() * swing - bus.pos;
    let steer = (1.45 * bus.forward().angle_to(aim)).clamp(-1., 1.);
    Input {
        throttle,
        brake,
        steer,
        door,
        reverse: false,
    }
}

fn drive(auto: bool) {
    let route = Route::vienna();
    let mut game = Game::new(&route, false, auto);
    let mut traffic = life::Traffic::default();
    let mut exchanges = Vec::new();
    let mut door_commands = 0;
    let mut elapsed = 0.;
    let dt = 1. / 60.;
    for _ in 0..(60 * 200) {
        let input = input_for(&game, &route);
        let passengers = game.boarding().is_some();
        door_commands += usize::from(input.door);
        let previous = game.bus.pos;
        traffic.step(&route, &game.bus, dt);
        game.step(&route, dt, input, &traffic.obstacles(&route));
        elapsed += dt;
        if !passengers && game.boarding().is_some() {
            exchanges.push(game.next);
        }
        assert!(
            game.contact.is_none(),
            "Kontakt bei {previous:?}: {:?}",
            game.contact
        );
        assert!(
            game.bus.pos.distance(previous) < 0.5,
            "Unfreiwillig versetzt bei {previous:?}"
        );
        if game.finished {
            break;
        }
    }
    assert!(
        game.finished,
        "Ende nicht erreicht bei {:?} nach {:.1} m",
        game.bus.pos, game.travel
    );
    assert_eq!(exchanges, [0, 1, 2]);
    assert_eq!(door_commands, if auto { 0 } else { 6 });
    assert!(game.done.into_iter().all(|served| served));
    assert!((710.0..750.0).contains(&game.travel));
    assert!(game.bus.pos.distance(route.stops[2]) < 1.);
    assert_eq!(game.bus.speed, 0.);
    assert_eq!(game.door, 0.);
    println!(
        "Automatik {auto}, {elapsed:.1} s, {:.1} m, {} Punkte, {}er-Kombo",
        game.travel, game.score, game.combo
    );
    assert!(game.score > 0);
    assert_eq!(game.combo, 4);
    assert_eq!(game.bend_points, 300);
    assert_eq!(game.combo_points, 150);
    assert_eq!(
        game.score,
        game.bend_points + game.halt_points + game.combo_points
    );
    assert!(game.halt_points > 360);
}

#[test]
fn all_three_stops_with_automatic_doors() {
    drive(true);
}

#[test]
fn all_three_stops_with_manual_doors() {
    drive(false);
}

fn keyboard_drive(practice: bool, hold_frames: usize) {
    let route = Route::vienna();
    let mut game = Game::new(&route, practice, true);
    let mut traffic = life::Traffic::default();
    let mut keys = Input::default();
    let mut contacts = 0;
    for frame in 0..60 * 200 {
        if frame % hold_frames == 0 {
            let aim = input_for(&game, &route);
            // Nur A/D und W/S. Wegen des nachlaufenden Lenkrads die Taste
            // etwas früher loslassen. Dazwischen bleiben alle Tasten unverändert.
            let turn = aim.steer - 0.1 * game.bus.steer;
            keys.steer = if turn.abs() > 0.18 { turn.signum() } else { 0. };
            keys.throttle = f32::from(aim.throttle > 0.3);
            keys.brake = f32::from(aim.brake > 0.3);
        }
        traffic.step(&route, &game.bus, 1. / 60.);
        let obstacles = traffic.obstacles(&route);
        let previous = game.bus.pos;
        let clear = game.contact.is_none();
        game.step(&route, 1. / 60., keys, &obstacles);
        assert!(
            game.bus.pos.distance(previous) < 0.5,
            "Zurückgesetzt bei {previous:?}"
        );
        if clear && game.contact.is_some() {
            contacts += 1;
        }
        if game.finished {
            break;
        }
    }
    println!(
        "Übung {practice}, Impuls {hold_frames}, {} Punkte, {contacts} Kontakte",
        game.score
    );
    assert!(game.finished, "Steckengeblieben bei {:?}", game.bus.pos);
    assert_eq!(game.done, [true; 3]);
    assert!(game.score > 0);
    assert!(
        contacts <= 3,
        "Zu viele Kontakte bei {hold_frames} Frames pro Tastendruck"
    );
}

#[test]
fn keyboard_from_neubaugasse() {
    for frames in [10, 12, 14] {
        keyboard_drive(true, frames);
    }
}

#[test]
fn keyboard_from_siebensterngasse() {
    for frames in [10, 12, 14] {
        keyboard_drive(false, frames);
    }
}
