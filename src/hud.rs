// SPDX-License-Identifier: AGPL-3.0-or-later
mod options;
#[cfg(any(target_os = "android", test))]
mod touch;
use super::Play;
use egui::{Align2, Color32 as C, FontId, Painter, Pos2, Rect, Shape, Stroke, pos2, vec2};
use egui_wgpu::{Renderer, ScreenDescriptor};
use oeffi_arcade::{
    game::{Approach, StopZone},
    route::Route,
};
pub use options::hit;
#[cfg(any(target_os = "android", test))]
pub use touch::Touches;

const RED: C = C::from_rgb(223, 26, 52);
const TURQUOISE: C = C::from_rgb(50, 227, 234);
const WHITE: C = C::WHITE;
const SOFT: C = C::from_rgb(193, 204, 217);
const GOLD: C = C::from_rgb(255, 197, 72);
const GREEN: C = C::from_rgb(78, 246, 160);

fn panel(p: &Painter, r: Rect, rad: u8) {
    p.rect_filled(r.translate(vec2(0., 3.)), rad, C::from_black_alpha(35));
    p.rect_filled(r, rad, C::from_rgba_unmultiplied(11, 21, 34, 234));
    p.rect_stroke(
        r,
        rad,
        Stroke::new(1.0_f32, C::from_white_alpha(34)),
        egui::StrokeKind::Inside,
    );
}

fn text(p: &Painter, at: Pos2, a: Align2, msg: impl ToString, sz: f32, c: C) {
    p.text(at, a, msg, FontId::proportional(sz), c);
}
fn left(p: &Painter, x: f32, y: f32, txt: impl ToString, sz: f32, c: C) {
    text(p, pos2(x, y), Align2::LEFT_CENTER, txt, sz, c);
}
fn center(p: &Painter, x: f32, y: f32, txt: impl ToString, sz: f32, c: C) {
    text(p, pos2(x, y), Align2::CENTER_CENTER, txt, sz, c);
}

fn stop_badge(p: &Painter, play: &Play, label: &str, name: &str) {
    panel(p, Rect::from_min_size(pos2(24., 24.), vec2(430., 73.)), 14);
    p.rect_filled(Rect::from_min_size(pos2(35., 34.), vec2(77., 52.)), 8, RED);
    center(p, 73., 60., play.route.line(), 30., WHITE);
    left(
        p,
        127.,
        45.,
        label,
        12.,
        if play.keys.paused { TURQUOISE } else { SOFT },
    );
    let width = p
        .layout_no_wrap(name.into(), FontId::proportional(21.), WHITE)
        .size()
        .x;
    left(p, 126., 70., name, 21. * (310. / width).min(1.), WHITE);
}

fn map(p: &Painter, play: &Play, anchor: Pos2, s: f32) {
    const POINTS_PER_METRE: f32 = 0.8;
    let route = &play.route;
    let bus = play.game.bus;
    let box_area = Rect::from_min_size(anchor, vec2(203., 152.));
    panel(p, box_area, 16);
    let p = &p.with_clip_rect(box_area.shrink(5.));
    let f = bus.forward();
    let car = anchor + vec2(101., 107.);
    let screen = |pt: glam::Vec2| {
        let v = pt - bus.pos;
        car + vec2(v.dot(f.perp()), -v.dot(f)) * POINTS_PER_METRE
    };
    for &[a, b] in &route.curbs {
        let [a, b] = [a, b].map(screen);
        if box_area.intersects(Rect::from_two_pos(a, b)) {
            p.line_segment([a, b], (1.7, C::from_rgb(68, 79, 91)));
        }
    }
    // Nur den Abschnitt um den Bus zeichnen, auch wenn sich die Linie kreuzt.
    let first = if play.game.practice {
        route.practice_start()
    } else {
        0
    };
    let last = play.game.terminus(route);
    let start = (s - 180.).max(route.at[first]);
    let end = (s + 180.).min(route.at[last]);
    let steps = ((end - start) / 2.).ceil() as usize;
    let path = (0..=steps)
        .map(|i| screen(route.frame((start + i as f32 * 2.).min(end)).0))
        .collect::<Vec<_>>();
    p.add(Shape::line(
        path.clone(),
        Stroke::new(9.0_f32, C::from_rgb(15, 77, 86)),
    ));
    p.add(Shape::line(path, Stroke::new(3.5f32, TURQUOISE)));
    for i in first..=last {
        let a = screen(route.stops[i]);
        if !box_area.expand(7.).contains(a) {
            continue;
        }
        let color = if play.game.done[i] {
            SOFT
        } else if play.game.next == i && play.game.zone(route).in_position(&bus) {
            GREEN
        } else {
            GOLD
        };
        p.circle_filled(a, 7., color);
        p.circle_filled(a, 3., C::BLACK);
    }
    p.add(Shape::convex_polygon(
        vec![
            car - vec2(0., 13.),
            car + vec2(10., 10.),
            car + vec2(0., 6.),
            car + vec2(-10., 10.),
        ],
        WHITE,
        Stroke::new(2.0_f32, C::from_rgb(12, 46, 74)),
    ));
    let a = box_area.left_bottom() + vec2(15., -15.);
    let b = a + vec2(50. * POINTS_PER_METRE, 0.);
    p.line_segment([a, b], (1.5, SOFT));
    for end in [a, b] {
        p.line_segment([end, end - vec2(0., 5.)], (1.5, SOFT));
    }
    center(p, a.x.midpoint(b.x), a.y - 12., "50 m", 12., WHITE);
}

fn speed(p: &Painter, play: &Play, c: Pos2) {
    let v = play.game.bus.speed.abs() * 3.6;
    p.circle_filled(c, 74., C::from_rgba_unmultiplied(11, 21, 34, 238));
    let at = |t: f32, r: f32| c + egui::Vec2::angled(2.35 + t * 4.73) * r;
    for i in 0..60 {
        let t = i as f32 / 60.;
        let col = if 60. * t < v {
            TURQUOISE
        } else if t > 0.83 {
            RED
        } else {
            C::from_rgb(98, 119, 135)
        };
        p.line_segment(
            [at(t, if i % 5 == 0 { 55. } else { 60. }), at(t, 66.)],
            (2.4, col),
        );
    }
    center(p, c.x, c.y - 10., format!("{v:.0}"), 46., WHITE);
    center(p, c.x, c.y + 19., "km/h", 15., SOFT);
    let gear = if play.keys.reversing() { "R" } else { "D" };
    p.rect_filled(
        Rect::from_center_size(c + vec2(0., 47.), vec2(27., 22.)),
        6,
        if play.keys.reversing() {
            RED
        } else {
            C::from_rgb(41, 64, 78)
        },
    );
    center(p, c.x, c.y + 47., gear, 15., WHITE);
}

fn stop_guidance(play: &Play) -> Option<(&'static str, C)> {
    let g = &play.game;
    if g.waiting_at_signal() {
        return Some((g.hint(), RED));
    }
    let zone = g.zone(&play.route);
    if g.finished || zone.center.distance(g.bus.pos) > 32. {
        return None;
    }
    if g.boarding().is_some() {
        return Some((g.hint(), GREEN));
    }
    Some(match zone.approach(&g.bus) {
        Approach::Before => ("In der gelben Zone halten", GOLD),
        Approach::Align => ("Bus ausrichten", GOLD),
        Approach::Overshot if play.keys.reversing() => ("Zurück zur Haltezone", GOLD),
        Approach::Overshot if cfg!(target_os = "android") => {
            ("Bremse halten zum Zurücksetzen", GOLD)
        }
        Approach::Overshot if play.keys.pad => ("LT halten zum Zurücksetzen", GOLD),
        Approach::Overshot => ("S halten zum Zurücksetzen", GOLD),
        Approach::Ready if !g.auto && cfg!(target_os = "android") => ("Türen öffnen", GREEN),
        Approach::Ready if !g.auto && play.keys.pad => ("A  Türen öffnen", GREEN),
        Approach::Ready if !g.auto => ("Leertaste  Türen öffnen", GREEN),
        Approach::Ready if g.bus.speed == 0. => ("Haltezone erreicht", GREEN),
        Approach::Ready | Approach::Brake => ("Jetzt anhalten", GREEN),
    })
}

fn paint(p: &Painter, play: &Play, w: f32, h: f32) {
    if play.keys.paused {
        options::paint(p, play, w, h);
        return;
    }
    let g = &play.game;
    let route = &play.route;
    let s = route.project(g.bus.pos).0;
    let zone = g.zone(route);
    let in_zone = zone.in_position(&g.bus);
    let past = if s > route.at[g.next] {
        zone.along(g.bus.pos) - StopZone::HALF_LENGTH
    } else {
        0.
    };
    let label = if g.practice && s < route.bends[first_practice_bend(route)] {
        "PROBEFAHRT"
    } else if in_zone {
        "IN DER HALTEZONE"
    } else if past > 0. {
        "ZUR HALTEZONE ZURÜCK"
    } else {
        "NÄCHSTER HALT"
    };
    let label = if g.practice {
        label.into()
    } else {
        format!("{label}   {}/{}", g.next + 1, route.at.len())
    };
    let (stop, gap) = next_target(play, s);
    stop_badge(p, play, &label, stop);
    text(
        p,
        pos2(437., 45.),
        Align2::RIGHT_CENTER,
        if in_zone {
            "OK".to_owned()
        } else if past > 0. {
            format!("{} m", past.ceil())
        } else {
            format!("{gap:.0} m")
        },
        15.,
        if in_zone {
            GREEN
        } else if past > 0. {
            GOLD
        } else {
            TURQUOISE
        },
    );
    panel(
        p,
        Rect::from_min_size(pos2(w - 192., 24.), vec2(168., 73.)),
        14,
    );
    left(p, w - 175., 45., "PUNKTE", 12., SOFT);
    left(p, w - 175., 71., g.score, 26., WHITE);
    text(
        p,
        pos2(w - 42., 65.),
        Align2::RIGHT_CENTER,
        format!("×{}", g.combo.max(1)),
        24.,
        GOLD,
    );

    // Nach dem Halt kann bereits die nächste enge Kurve folgen.
    if !g.notice.is_empty() {
        let color = if g.contact.is_some() { GOLD } else { WHITE };
        let notice = p.layout_no_wrap(g.notice.clone(), FontId::proportional(17.), color);
        let r = Rect::from_min_size(
            pos2(w - 56. - notice.size().x, 109.),
            vec2(notice.size().x + 32., 38.),
        );
        panel(p, r, 16);
        p.galley(r.center() - notice.size() * 0.5, notice, color);
    }
    let guidance = stop_guidance(play)
        .map(|(message, color)| (message.to_owned(), color, 0.))
        .or_else(|| turn_guidance(route, s).map(|(message, sign)| (message, WHITE, sign)));
    if let Some((banner, color, arrow_sign)) = guidance {
        let r = Rect::from_center_size(pos2(w * 0.5, 60.), vec2(294., 46.));
        panel(p, r, 22);
        if arrow_sign != 0. {
            let origin = r.left_center() + vec2(27., 0.);
            let tip = origin + vec2(arrow_sign * 11., 0.);
            let stroke = (4., TURQUOISE);
            p.line_segment([origin - vec2(10. * arrow_sign, 0.), tip], stroke);
            for y in [-9., 9.] {
                p.line_segment([tip, origin + vec2(arrow_sign, y)], stroke);
            }
        }
        center(
            p,
            r.center().x + if arrow_sign == 0. { 0. } else { 9. },
            r.center().y,
            banner,
            18.,
            color,
        );
        if let Some(t) = g.boarding() {
            p.line_segment(
                [
                    r.left_bottom() + vec2(20., -3.),
                    r.left_bottom() + vec2(20. + t * 254., -3.),
                ],
                (3., TURQUOISE),
            );
        }
    }
    if let Some(hit) = g.contact {
        let x = w * 0.5;
        let y = 133.;
        panel(p, Rect::from_center_size(pos2(x, y), vec2(46., 84.)), 10);
        for i in 0..2 {
            p.rect_filled(
                Rect::from_center_size(pos2(x, y - 17. + 34. * i as f32), vec2(17., 31.)),
                3,
                SOFT,
            );
        }
        p.circle_filled(
            pos2(
                x + if hit.right { 12. } else { -12. },
                y + if hit.rear { 17. } else { -17. },
            ),
            6.,
            GOLD,
        );
    }
    let bottom = if cfg!(target_os = "android") {
        h - 136.
    } else {
        h
    };
    let dial = if cfg!(target_os = "android") {
        pos2(136., h - 336.)
    } else {
        pos2(103., bottom - 102.)
    };
    speed(p, play, dial);
    map(p, play, pos2(w - 227., bottom - 176.), s);
    if !cfg!(target_os = "android") {
        shortcuts(p, play, w, h);
    }
    options::during_drive(p, play, w, h);
    if results_visible(play) {
        let overlay = Rect::from_min_max(Pos2::ZERO, pos2(w, h));
        p.rect_filled(overlay, 0, C::from_black_alpha(143));
        let c = overlay.center();
        let card = Rect::from_center_size(c, vec2(554., 404.));
        panel(p, card, 22);
        let x = card.left() + 34.;
        let y = card.top() + 35.;
        left(
            p,
            x,
            y,
            format!("ÖFFI ARCADE     /     WIEN     /     {}", route.line()),
            15.,
            TURQUOISE,
        );
        left(
            p,
            x,
            y + 55.,
            format!("{} erreicht", route.names[g.terminus(route)]),
            if route.donaustadt() { 25. } else { 32. },
            WHITE,
        );
        left(p, x, y + 110., format!("{} Punkte", g.score), 38., GOLD);
        let (n, total) = served(play);
        for (i, (label, points)) in [
            (
                format!("Haltegenauigkeit   ·   {n}/{total} bedient"),
                g.halt_points,
            ),
            ("Saubere Kurven".to_owned(), g.bend_points),
            ("Kombobonus".to_owned(), g.combo_points),
        ]
        .into_iter()
        .enumerate()
        {
            let row = y + 175. + i as f32 * 36.;
            left(p, x, row, label, 19., SOFT);
            text(
                p,
                pos2(card.right() - 35., row),
                Align2::RIGHT_CENTER,
                points,
                19.,
                WHITE,
            );
        }
        #[cfg(not(target_os = "android"))]
        {
            let keys = if play.keys.pad {
                "Ansicht   Neustart       Steuerkreuz   Fahrt wählen"
            } else {
                "R   Neustart      1   Kurve      2   Ganze Fahrt      Esc   Menü"
            };
            left(p, x, y + 319., keys, 17., WHITE);
        }
    }
    #[cfg(target_os = "android")]
    touch::paint(p, play, w, h);
}

fn shortcuts(p: &Painter, play: &Play, w: f32, h: f32) {
    let keys = if play.keys.reverse && play.keys.pad {
        "RT  Rückwärts     LT  Bremse     X  Vorwärtsgang     Menü  Optionen"
    } else if play.keys.reverse {
        "W  Rückwärts     S  Bremse     Q  Vorwärtsgang     P  Optionen"
    } else if play.keys.reversing() && play.keys.pad {
        "LT  Rückwärts     Loslassen zum Bremsen     RT  Vorwärts"
    } else if play.keys.reversing() {
        "S / ↓  Rückwärts     Loslassen zum Bremsen     W / ↑  Vorwärts"
    } else if play.keys.pad {
        if play.game.auto {
            "RT  Gas    LT  Bremse / Rückwärts    Y  Kamera    Menü  Optionen"
        } else {
            "RT  Gas    LT  Bremse / Rückwärts    Y  Kamera    A  Türen    Menü  Optionen"
        }
    } else if play.game.auto {
        "WASD  Fahren      C  Kamera      T  Türen auto      P  Optionen"
    } else {
        "WASD  Fahren      C  Kamera      Leertaste  Türen      P  Optionen"
    };
    panel(
        p,
        Rect::from_center_size(pos2(w * 0.5, h - 41.), vec2(511., 36.)),
        17,
    );
    center(p, w * 0.5, h - 41., keys, 15., WHITE);
}

pub struct Hud {
    ctx: egui::Context,
    gpu: Renderer,
}
impl Hud {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        Self {
            ctx: egui::Context::default(),
            gpu: Renderer::new(device, format, Default::default()),
        }
    }
    pub fn draw(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        size: [u32; 2],
        play: &Play,
    ) {
        let zoom = options::screen_scale(size);
        let dims = vec2(size[0] as f32, size[1] as f32) / zoom;
        let mut input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, dims)),
            ..Default::default()
        };
        input
            .viewports
            .get_mut(&egui::ViewportId::ROOT)
            .unwrap()
            .native_pixels_per_point = Some(zoom);
        let mut output = self.ctx.run_pass(input, |ctx| {
            paint(&ctx.debug_painter(), play, dims.x, dims.y)
        });
        let shapes = self.ctx.tessellate(output.shapes, output.pixels_per_point);
        for (id, delta) in &output.textures_delta.set {
            for piece in delta {
                self.gpu.update_texture(device, queue, *id, piece);
            }
        }
        let screen = ScreenDescriptor {
            size_in_pixels: size,
            pixels_per_point: output.pixels_per_point,
        };
        let cmds = self
            .gpu
            .update_buffers(device, queue, encoder, &shapes, &screen);
        if !cmds.is_empty() {
            queue.submit(cmds);
        }
        let pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        self.gpu
            .render(&mut pass.forget_lifetime(), &shapes, &screen);
        for id in &output.textures_delta.free {
            self.gpu.free_texture(id);
        }
        output.textures_delta.clear();
    }
}

fn first_practice_bend(route: &Route) -> usize {
    let start = route.at[route.practice_start()];
    route.bends.partition_point(|&s| s <= start)
}

fn turn_guidance(route: &Route, s: f32) -> Option<(String, f32)> {
    let i = route.bends.partition_point(|&b| b < s - 7.);
    let bend = *route.bends.get(i)?;
    let d = (bend - s).max(0.);
    if d >= 70. {
        return None;
    }
    let before = route.frame(bend - 15.).1;
    let after = route.frame(bend + 15.).1;
    let sign = before.perp_dot(after).signum();
    let name = match i
        .checked_sub(first_practice_bend(route))
        .filter(|_| !route.donaustadt())
    {
        Some(0) => "Schadekgasse",
        Some(1) if (14.0..52.0).contains(&d) => "Links ausholen",
        Some(1) => "Kaunitzgasse",
        _ if sign < 0. => "Links abbiegen",
        _ => "Rechts abbiegen",
    };
    Some((format!("{name}   ·   {d:.0} m"), sign))
}

fn next_target(play: &Play, s: f32) -> (&str, f32) {
    let g = &play.game;
    let route = &play.route;
    if g.practice && !route.donaustadt() {
        let first = route.bends[first_practice_bend(route)];
        if s < first {
            return ("Schadekgasse", first - s);
        }
    }
    (&route.names[g.next], (route.at[g.next] - s).max(0.))
}
fn served(play: &Play) -> (usize, usize) {
    let last = play.game.terminus(&play.route);
    let first = if play.game.practice { last } else { 0 };
    let active = &play.game.done[first..=last];
    (active.iter().filter(|v| **v).count(), active.len())
}
fn results_visible(play: &Play) -> bool {
    play.game.finished && !play.keys.paused
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hud_font_covers_route_labels() {
        let ctx = egui::Context::default();
        let mut out = ctx.run_pass(Default::default(), |ctx| {
            assert!(ctx.fonts_mut(|f| {
                f.has_glyphs(&FontId::proportional(18.), "13AÖffiStraßeNÄCHSTERHALT")
            }));
        });
        out.textures_delta.clear();
    }

    fn painted(play: &Play) -> Vec<Shape> {
        let mut output = egui::Context::default().run_pass(Default::default(), |ctx| {
            paint(&ctx.debug_painter(), play, 1280., 720.)
        });
        output.textures_delta.clear();
        output.shapes.into_iter().map(|s| s.shape).collect()
    }

    #[test]
    fn arrow_follows_the_bend_even_on_a_mirrored_route() {
        let mut play = Play::new(false, true);
        play.game.next = 2;
        play.game.bus.pos = play.route.frame(play.route.bends[0] - 25.).0;
        for right in [false, true] {
            if right {
                for point in &mut play.route.route {
                    point.x *= -1.;
                }
                play.game.bus.pos.x *= -1.;
            }
            let arrow = painted(&play).into_iter().find_map(|s| match s {
                Shape::LineSegment {
                    points: [from, to],
                    stroke,
                } if stroke.color == TURQUOISE && from.y == to.y && from.y < 100. => {
                    Some(to.x > from.x)
                }
                _ => None,
            });
            assert_eq!(arrow, Some(right));
        }
    }

    #[test]
    fn minimap_limits_the_drawn_route_to_the_bus_neighbourhood() {
        let play = Play::new(false, true);
        let shapes = painted(&play);
        assert!(
            shapes.iter().any(|s| matches!(s,
                Shape::Text(t) if t.galley.text() == "50 m" && t.pos.y > 650.
            )),
            "Maßstab fehlt"
        );
        let path = shapes
            .into_iter()
            .find_map(|s| match s {
                Shape::Path(path) if !path.closed => Some(path.points),
                _ => None,
            })
            .expect("Linie fehlt");
        let bus = pos2(1154., 651.);
        assert!(path.iter().any(|pt| pt.distance(bus) < 3.));
        assert!(path.iter().any(|pt| pt.y < bus.y - 90.));
        assert!(path.iter().all(|pt| pt.distance(bus) < 240.));
    }

    #[test]
    fn active_stop_shows_progress_without_counting_a_missed_stop_as_served() {
        let mut play = Play::new(false, true);
        play.game.next = 2;
        play.game.done[0] = true;
        assert!(painted(&play).iter().any(|s| matches!(s,
            Shape::Text(t) if t.galley.text().contains("3/3")
        )));
        assert_eq!(served(&play), (1, 3));
    }

    #[test]
    fn long_stop_names_fit_the_badge_while_driving_and_paused() {
        let mut play = Play::line(false, true);
        let name = "Margaretenplatz/Schönbrunner Straße";
        play.game.next = play.route.names.iter().position(|n| n == name).unwrap();
        for paused in [false, true] {
            play.keys.paused = paused;
            let bounds = painted(&play)
                .into_iter()
                .find_map(|s| match s {
                    Shape::Text(t) if t.galley.text() == name => Some(t.visual_bounding_rect()),
                    _ => None,
                })
                .expect("Stationsname fehlt");
            assert!(bounds.right() < 454., "{bounds:?}");
        }
    }

    #[test]
    fn a_stop_further_along_the_line_is_not_behind_the_bus_after_a_hairpin() {
        let mut play = Play::new(false, true);
        play.game.next = 2;
        // Die letzte Haltestelle wird auf einem Gegenstück der Strecke angefahren.
        let n = play.route.route.len();
        play.route.route[n - 1].y -= 30.;
        play.route.route[n - 2].y -= 20.;
        assert!(painted(&play).iter().any(|s| matches!(s,
            Shape::Text(t) if t.galley.text().contains("NÄCHSTER HALT")
        )));
    }

    #[test]
    fn practice_uses_the_bends_after_neubaugasse_and_only_counts_its_own_stop() {
        let mut play = Play::line(true, true);
        assert_eq!(next_target(&play, play.route.at[6]).0, "Schadekgasse");
        assert_eq!(served(&play), (0, 1));
        play.game.done[7] = true;
        assert_eq!(served(&play), (1, 1));
    }

    #[test]
    fn results_name_the_arrival_stop() {
        let mut play = Play::line(false, true);
        play.game.next = 17;
        play.game.done.fill(true);
        play.game.done[5] = false;
        play.game.finished = true;
        assert_eq!(served(&play), (17, 18));
        assert!(painted(&play).iter().any(|s| matches!(s,
            Shape::Text(t) if t.galley.text().contains("Hauptbahnhof erreicht")
        )));
    }

    #[test]
    fn scoring_notice_keeps_the_next_turn_visible() {
        let mut play = Play::line(false, true);
        play.game.next = 1;
        play.game.bus.pos = play.route.frame(play.route.bends[0] - 25.).0;
        play.game.notice = "Halt  +200".into();
        let shapes = painted(&play);
        for expected in ["Links abbiegen", "+200"] {
            assert!(
                shapes.iter().any(|s| matches!(s,
                    Shape::Text(t) if t.galley.text().contains(expected)
                )),
                "{expected}"
            );
        }
    }

    #[test]
    fn long_missed_stop_notice_fits_inside_its_panel() {
        let mut play = Play::new(false, true);
        play.game.next = 1;
        play.game.notice = "Margaretenplatz/Schönbrunner Straße verpasst".into();
        let shapes = painted(&play);
        let notice = shapes
            .iter()
            .find_map(|s| match s {
                Shape::Text(t) if t.galley.text() == play.game.notice => {
                    Some(t.visual_bounding_rect())
                }
                _ => None,
            })
            .unwrap();
        assert!(
            shapes.iter().any(|s| matches!(s,
                Shape::Rect(panel) if panel.rect.shrink(5.).contains_rect(notice)
            )),
            "{notice:?}"
        );
    }

    #[test]
    fn menu_pointer_matches_the_painted_controls_at_different_scales() {
        use crate::Quality;
        use crate::menu::{Action, Page};
        let mut play = Play::new(false, true);
        for (size, factor, delta) in [
            ([1280, 720], 1., 0.),
            ([1600, 900], 1.25, 0.),
            ([1920, 1200], 1.5, 40.),
        ] {
            let hit = |play: &Play, x, y| super::hit(play, size, glam::vec2(x, y) * factor);
            assert_eq!(hit(&play, 1040., 59.), Some(Action::Pause));
            play.activate(Action::Pause);
            assert_eq!(hit(&play, 640., 360.), None);
            assert_eq!(
                hit(&play, 1185., 300. + delta),
                Some(Action::SelectLine(crate::menu::Line::Seestadt))
            );
            assert_eq!(
                hit(&play, 1080., 300. + delta),
                Some(Action::SelectLine(crate::menu::Line::Wegmayersiedlung))
            );
            assert_eq!(
                hit(&play, 980., 300. + delta),
                Some(Action::SelectLine(crate::menu::Line::Essling))
            );
            assert_eq!(hit(&play, 1030., 398. + delta), Some(Action::StartTrip));
            play.activate(hit(&play, 980., 118. + delta).unwrap());
            assert_eq!(
                hit(&play, 875., 211. + delta),
                Some(Action::SetQuality(Quality::Tablet))
            );
            assert_eq!(
                hit(&play, 1190., 211. + delta),
                Some(Action::SetQuality(*crate::menu::PROFILES.last().unwrap()))
            );
            assert_eq!(
                hit(&play, 1180., 392. + delta),
                None,
                "DLSS ist nicht verfügbar"
            );
            let help = hit(&play, 1180., 118. + delta).unwrap();
            assert_eq!(help, Action::Show(Page::Help));
            play.activate(help);
            assert_eq!(
                hit(&play, 875., 211. + delta),
                None,
                "Verdeckte Optionen sind inaktiv"
            );
            play.activate(Action::Continue);
        }
    }

    #[test]
    fn zone_guidance_tells_the_driver_when_to_stop_and_how_to_reverse() {
        let mut p = Play::new(false, false);
        p.game.next = 1;
        p.keys.pad = true;
        let at = p.route.at[1];
        let place = |p: &mut Play, offset| {
            let (pos, f) = p.route.frame(at + offset);
            p.game.bus = oeffi_arcade::drive::Bus::new(pos, f.x.atan2(-f.y));
            p.tick(0.02);
        };
        place(&mut p, -24.);
        assert_eq!(stop_guidance(&p), Some(("In der gelben Zone halten", GOLD)));
        place(&mut p, -9.);
        assert_eq!(stop_guidance(&p), Some(("A  Türen öffnen", GREEN)));
        p.game.bus.speed = 4.;
        assert_eq!(stop_guidance(&p), Some(("Jetzt anhalten", GREEN)));
        place(&mut p, 16.);
        assert_eq!(
            stop_guidance(&p),
            Some(("LT halten zum Zurücksetzen", GOLD))
        );
        p.keys.pad = false;
        assert_eq!(stop_guidance(&p), Some(("S halten zum Zurücksetzen", GOLD)));
        place(&mut p, 34.);
        assert_eq!(stop_guidance(&p), None);
    }

    #[test]
    fn practice_continues_to_the_real_target_and_counts_only_actual_halts() {
        let mut p = Play::new(true, true);
        p.game.bus.pos = p.route.frame(p.route.bends[0] + 30.).0;
        let (place, gap) = next_target(&p, p.route.project(p.game.bus.pos).0);
        assert_eq!(place, "Haus des Meeres");
        assert!(gap > 270.);
        assert_eq!(served(&p), (0, 1));
        p.game.done[2] = true;
        assert_eq!(served(&p), (1, 1));
    }
    #[test]
    fn escape_opens_help_from_the_result() {
        let mut p = Play::new(false, true);
        p.game.finished = true;
        p.key(winit::keyboard::KeyCode::Escape);
        assert!(!results_visible(&p));
    }
}
