// SPDX-License-Identifier: AGPL-3.0-or-later
//! Fahrtablauf und Wertung unabhängig von der Lenkung.
use oeffi_arcade::{
    drive::Bus,
    game::{Game, Input, StopZone},
    route::Route,
};

fn place(game: &mut Game, route: &Route, s: f32) {
    let (p, f) = route.frame(s);
    game.bus = Bus::new(p, f.x.atan2(-f.y));
}

#[test]
fn overshooting_the_terminus_requires_a_fresh_approach() {
    let route = Route::vienna();
    let mut game = Game::new(&route, true, true);
    let end = *route.at.last().unwrap();
    place(&mut game, &route, end + 12.);
    game.step(&route, 0.1, Input::default(), &[]);
    game.step(&route, 5., Input::default(), &[]);
    assert!(!game.finished && game.boarding().is_none());
    assert_eq!(game.score, 0);
    let (s, x) = route.project(game.bus.pos);
    assert!(s < end - StopZone::HALF_LENGTH && x.abs() < 0.1);
}

#[test]
fn recovery_before_two_close_turns_leaves_room_for_the_trailer() {
    let mut route = Route::vienna();
    let first = route.at[1] + 30.;
    route.bends = [first, first + 34.].into();
    let mut game = Game::new(&route, true, false);
    let (p, f) = route.frame(first + 43.);
    game.bus.pos = p + f.perp() * 12.;
    game.step(&route, 0.1, Input::default(), &[]);
    let (s, x) = route.project(game.bus.pos);
    assert!(
        x.abs() < 0.1 && s <= first - 24.,
        "s = {s}, erste Kurve bei {first}"
    );
}

#[test]
fn every_stop_to_hauptbahnhof_scores_once_except_the_departure() {
    let route = Route::full();
    let mut game = Game::new(&route, false, true);
    for (i, &s) in route.at.iter().enumerate() {
        assert_eq!(game.next, i);
        assert!(!game.finished);
        place(&mut game, &route, s);
        game.step(&route, 5., Input::default(), &[]);
        assert!(game.done[i]);
    }
    assert!(game.finished);
    assert_eq!(game.next, 17);
    assert_eq!(game.halt_points, 3400);
    assert_eq!(game.combo_points, 3400);
    assert_eq!(game.score, 6800);
    game.step(&route, 5., Input::default(), &[]);
    assert_eq!(game.score, 6800);
}

#[test]
fn passing_a_later_stop_ends_the_combo_after_the_correction_window() {
    let route = Route::full();
    let mut game = Game::new(&route, false, true);
    for &s in &route.at[..16] {
        place(&mut game, &route, s);
        game.step(&route, 5., Input::default(), &[]);
    }
    assert_eq!(game.combo, 15);
    place(&mut game, &route, route.at[16] + 29.);
    game.step(&route, 0.1, Input::default(), &[]);
    assert_eq!(game.next, 16);
    place(&mut game, &route, route.at[16] + 31.);
    game.step(&route, 0.1, Input::default(), &[]);
    assert_eq!(game.next, 17);
    assert_eq!(game.combo, 0);
    assert!(game.notice.contains("Kolschitzkygasse"));
    place(&mut game, &route, route.at[17]);
    game.step(&route, 5., Input::default(), &[]);
    assert!(game.finished);
    assert_eq!(game.done[15..], [true, false, true]);
    assert_eq!(game.score, 5825);
}

#[test]
fn practice_on_the_full_line_only_serves_haus_des_meeres() {
    let route = Route::full();
    let mut game = Game::new(&route, true, true);
    assert!(game.bus.pos.distance(route.stops[6]) < 0.1);
    assert_eq!(game.next, 7);
    place(&mut game, &route, route.at[7] + 35.);
    game.step(&route, 0.1, Input::default(), &[]);
    assert_eq!(game.next, 7);
    assert!(route.project(game.bus.pos).0 < route.at[7] - StopZone::HALF_LENGTH);
    place(&mut game, &route, route.at[7]);
    game.step(&route, 5., Input::default(), &[]);
    assert!(game.finished && game.done[7] && !game.done[8]);
    assert_eq!(game.score, 200);
}

#[test]
fn recovery_does_not_leave_the_rear_inside_an_obstacle() {
    let route = Route::vienna();
    let mut game = Game::new(&route, false, true);
    game.step(&route, 5., Input::default(), &[]);
    let s = route.at[0] + 70.;
    let (p, f) = route.frame(s);
    game.bus.pos = p + f.perp() * 12.;
    let barrier = [route.frame(s - 25.).0; 2];
    game.step(&route, 0.1, Input::default(), &[barrier]);
    assert!(!game.bus.hits(barrier));
    assert!(game.bus.curb_contact(&route.curbs).is_none());
    let (back, x) = route.project(game.bus.pos);
    assert!(back < s && x.abs() < 0.1);
}

#[test]
fn the_map_may_end_directly_at_the_terminus() {
    let mut route = Route::vienna();
    let end = *route.route.last().unwrap();
    let s = route.project(end).0;
    *route.at.last_mut().unwrap() = s;
    *route.stops.last_mut().unwrap() = end;
    let mut game = Game::new(&route, true, true);
    place(&mut game, &route, s + 25.);
    game.step(&route, 0.1, Input::default(), &[]);
    assert!(route.project(game.bus.pos).0 < s - StopZone::HALF_LENGTH);
}

#[test]
fn three_bends_award_three_clean_passes_even_on_a_return_trip() {
    let mut route = Route::vienna();
    route.bends.insert(0, route.at[0] + 60.);
    route.curbs.clear();
    let mut game = Game::new(&route, false, true);
    game.step(&route, 5., Input::default(), &[]);
    for &bend in route.bends.iter().cycle().take(6) {
        for offset in [-10., 26.] {
            place(&mut game, &route, bend + offset);
            game.bus.speed = 4.;
            game.step(&route, 0.02, Input::default(), &[]);
        }
    }
    assert_eq!(game.bend_points, 450);
    assert_eq!(game.halt_points, 0);
}

#[test]
fn recovery_waits_for_a_vehicle_blocking_the_only_landing_spot() {
    let route = Route::vienna();
    let mut game = Game::new(&route, true, false);
    let start = game.bus.pos;
    let obstacle = [start; 2];
    game.bus.pos += 12. * game.bus.forward().perp();
    game.bus.speed = 2.;
    game.step(&route, 0.1, Input::default(), &[obstacle]);
    assert!(!game.bus.hits(obstacle));
    assert_eq!(game.bus.speed, 0.);
    game.step(&route, 0.1, Input::default(), &[]);
    assert!(game.bus.pos.distance(start) < 0.1);
}
