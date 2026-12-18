// SPDX-License-Identifier: AGPL-3.0-or-later
use oeffi_arcade::{
    game::{Game, Input},
    route::Route,
};
pub fn input_for(game: &Game, route: &Route) -> Input {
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
    let aim = if route.is_full() {
        // Auch beim Ausholen vor engen Kurven präzise der Vorderachslinie folgen.
        route.frame(s + 1.8).0 - bus.pos
    } else {
        // Die Kurztests simulieren auch längere Tastendrücke und brauchen
        // dafür mehr Vorlauf und ein weiteres Ausholen vor der Kaunitzgasse.
        let (p, forward) = route.frame(s + 4.0);
        let bend = (s - route.bends[1]).abs();
        let swing = 0.90 * ((8.0 - bend) / 7.0).clamp(0., 1.);
        p - forward.perp() * swing - bus.pos
    };
    let steer = (1.45 * bus.forward().angle_to(aim)).clamp(-1., 1.);
    Input {
        throttle,
        brake,
        steer,
        door,
        reverse: false,
    }
}
