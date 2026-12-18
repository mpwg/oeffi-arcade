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
    let mut exchanges = Vec::new();
    let mut door_commands = 0;
    let mut elapsed = 0.;
    let dt = 1. / 60.;
    for _ in 0..(60 * 200) {
        let input = input_for(&game, &route);
        let passengers = game.boarding().is_some();
        door_commands += usize::from(input.door);
        let previous = game.bus.pos;
        game.step(&route, dt, input, &life::obstacles(&route, elapsed));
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
}

#[test]
fn all_three_stops_with_automatic_doors() {
    drive(true);
}

#[test]
fn all_three_stops_with_manual_doors() {
    drive(false);
}
