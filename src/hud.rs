use crate::Play;
use egui::{Align2, Color32 as C, FontId, Painter, Pos2, Rect, Shape, Stroke, pos2, vec2};
use egui_wgpu::{Renderer, ScreenDescriptor};
use oeffi_arcade::game::{Approach, StopZone};

const RED: C = C::from_rgb(223, 26, 52);
const TURQUOISE: C = C::from_rgb(50, 227, 234);
const WHITE: C = C::WHITE;
const SOFT: C = C::from_rgb(193, 204, 217);
const GOLD: C = C::from_rgb(255, 197, 72);
const GREEN: C = C::from_rgb(78, 246, 160);
const STOPS: [&str; 3] = ["Siebensterngasse", "Neubaugasse", "Haus des Meeres"];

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

fn map(p: &Painter, play: &Play, anchor: Pos2) {
    let route = &play.route;
    let bus = play.game.bus;
    let box_area = Rect::from_min_size(anchor, vec2(203., 152.));
    panel(p, box_area, 16);
    let p = &p.with_clip_rect(box_area.shrink(5.));
    let f = bus.forward();
    let car = anchor + vec2(101., 107.);
    let screen = |pt: glam::Vec2| {
        let v = pt - bus.pos;
        car + vec2(v.dot(f.perp()), -v.dot(f)) * 1.13
    };
    for &[a, b] in &route.curbs {
        let [a, b] = [a, b].map(screen);
        if box_area.intersects(Rect::from_two_pos(a, b)) {
            p.line_segment([a, b], (1.7, C::from_rgb(68, 79, 91)));
        }
    }
    let path = route.route.iter().copied().map(screen).collect::<Vec<_>>();
    p.add(Shape::line(
        path.clone(),
        Stroke::new(9.0_f32, C::from_rgb(15, 77, 86)),
    ));
    p.add(Shape::line(path, Stroke::new(3.5f32, TURQUOISE)));
    for (i, s) in route.stops.iter().enumerate() {
        let a = screen(*s);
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
    left(p, anchor.x + 14., anchor.y + 18., "WIEN", 13., SOFT);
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
        Approach::Overshot if play.keys.pad => ("LT halten zum Zurücksetzen", GOLD),
        Approach::Overshot => ("S halten zum Zurücksetzen", GOLD),
        Approach::Ready if !g.auto && play.keys.pad => ("A  Türen öffnen", GREEN),
        Approach::Ready if !g.auto => ("Leertaste  Türen öffnen", GREEN),
        Approach::Ready if g.bus.speed == 0. => ("Haltezone erreicht", GREEN),
        Approach::Ready | Approach::Brake => ("Jetzt anhalten", GREEN),
    })
}

fn paint(p: &Painter, play: &Play, w: f32, h: f32) {
    let g = &play.game;
    let route = &play.route;
    let s = route.project(g.bus.pos).0;
    let zone = g.zone(route);
    let in_zone = zone.in_position(&g.bus);
    let past = zone.along(g.bus.pos) - StopZone::HALF_LENGTH;
    let label = if g.practice && s < route.bends[0] {
        "PROBEFAHRT"
    } else if in_zone {
        "IN DER HALTEZONE"
    } else if past > 0. {
        "ZUR HALTEZONE ZURÜCK"
    } else {
        "NÄCHSTER HALT"
    };
    panel(p, Rect::from_min_size(pos2(24., 24.), vec2(351., 73.)), 14);
    p.rect_filled(Rect::from_min_size(pos2(35., 34.), vec2(77., 52.)), 8, RED);
    center(p, 73., 60., "13A", 30., WHITE);
    left(p, 127., 45., label, 12., SOFT);
    let (stop, gap) = next_target(play);
    left(p, 126., 70., stop, 21., WHITE);
    text(
        p,
        pos2(358., 45.),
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

    let mut banner = String::new();
    let mut arrow_sign = 0.;
    if let Some((i, d)) = route
        .bends
        .iter()
        .enumerate()
        .map(|(i, b)| (i, b - s))
        .find(|(_, d)| (-7.0..70.).contains(d))
    {
        arrow_sign = if i == 0 { -1. } else { 1. };
        let name = if i == 0 {
            "Schadekgasse"
        } else {
            "Kaunitzgasse"
        };
        banner = if i == 1 && (14.0..52.0).contains(&d) {
            format!("Links ausholen   ·   {d:.0} m")
        } else {
            format!("{}    {:.0} m", name, d.max(0.))
        };
    }
    let mut banner_color = WHITE;
    if !g.notice.is_empty() {
        arrow_sign = 0.;
        banner.clone_from(&g.notice);
    }
    if let Some((message, color)) = stop_guidance(play) {
        arrow_sign = 0.;
        banner = message.into();
        banner_color = color;
    }
    if !banner.is_empty() {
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
            if g.contact.is_some() {
                GOLD
            } else {
                banner_color
            },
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
    speed(p, play, pos2(103., h - 102.));
    map(p, play, pos2(w - 227., h - 176.));
    let keys = if play.keys.reverse && play.keys.pad {
        "RT  Rückwärts     LT  Bremse     X  Vorwärtsgang     Menü  Hilfe"
    } else if play.keys.reverse {
        "W  Rückwärts     S  Bremse     Q  Vorwärtsgang     P  Hilfe"
    } else if play.keys.reversing() && play.keys.pad {
        "LT  Rückwärts     Loslassen zum Bremsen     RT  Vorwärts"
    } else if play.keys.reversing() {
        "S / ↓  Rückwärts     Loslassen zum Bremsen     W / ↑  Vorwärts"
    } else if play.keys.pad {
        if g.auto {
            "RT  Gas    LT  Bremse / Rückwärts    Y  Kamera    Menü  Hilfe"
        } else {
            "RT  Gas    LT  Bremse / Rückwärts    Y  Kamera    A  Türen    Menü  Hilfe"
        }
    } else if g.auto {
        "WASD  Fahren      C  Kamera      T  Türen auto      P  Pause & Hilfe"
    } else {
        "WASD  Fahren      C  Kamera      Leertaste  Türen      P  Pause & Hilfe"
    };
    panel(
        p,
        Rect::from_center_size(pos2(w * 0.5, h - 41.), vec2(511., 36.)),
        17,
    );
    center(p, w * 0.5, h - 41., keys, 15., WHITE);
    if play.keys.paused || g.finished {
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
            "ÖFFI ARCADE     /     WIEN     /     13A",
            15.,
            TURQUOISE,
        );
        if results_visible(play) {
            left(p, x, y + 55., "Haus des Meeres erreicht", 32., WHITE);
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
            let keys = if play.keys.pad {
                "Ansicht   Neustart       Steuerkreuz   Fahrt wählen"
            } else {
                "R   Neustart      1   Kurve      2   Ganze Fahrt      Esc   Menü"
            };
            left(p, x, y + 319., keys, 17., WHITE);
        } else {
            left(p, x, y + 43., "Fahrt pausiert", 30., WHITE);
            let rows = if play.keys.pad {
                [
                    "Stick links  Lenken      RT / LT  Gas und Bremse",
                    "Stick rechts  Umsehen      Y  Kamera",
                    "LT halten  Rückwärts      X  Gang wechseln      B  Hupen",
                    "A  Türen bedienen      RB  Türmodus",
                    "Steuerkreuz links  Kurve      rechts  Ganze Fahrt",
                    "Ansicht  Neustart      Menü  Weiter",
                ]
            } else {
                [
                    "WASD / Pfeile  Fahren      S halten  Rückwärts      Q  Gang",
                    "Maus ziehen  Umsehen      C  Kamera",
                    "T  Türmodus      Leertaste  Türen bedienen",
                    "H  Hupe      M  Ton an / aus      R  Neustart",
                    "1  Kurve üben      2  Ganze Fahrt",
                    "P  Weiter      Esc  Beenden",
                ]
            };
            for (i, row) in rows.iter().enumerate() {
                left(p, x, y + 94. + 31. * i as f32, row, 17., WHITE);
            }
            left(
                p,
                x,
                y + 290.,
                if play.keys.silent {
                    "Ton aus"
                } else {
                    "Ton an"
                },
                14.,
                GOLD,
            );
            left(
                p,
                x,
                y + 323.,
                "Datenquelle: Stadt Wien – data.wien.gv.at  ·  CC BY 4.0",
                13.,
                SOFT,
            );
            left(
                p,
                x,
                y + 342.,
                "© OpenStreetMap-Mitwirkende  ·  ODbL  ·  openstreetmap.org/copyright",
                13.,
                SOFT,
            );
        }
    }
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
        let zoom = (size[0] as f32 / 1280.).min(size[1] as f32 / 720.);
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
        let output = self.ctx.run(input, |ctx| {
            paint(&ctx.debug_painter(), play, dims.x, dims.y)
        });
        let shapes = self.ctx.tessellate(output.shapes, output.pixels_per_point);
        for (id, delta) in &output.textures_delta.set {
            self.gpu.update_texture(device, queue, *id, delta);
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
    }
}

fn next_target(play: &Play) -> (&'static str, f32) {
    let g = &play.game;
    let s = play.route.project(g.bus.pos).0;
    if g.practice && s < play.route.bends[0] {
        ("Schadekgasse", (play.route.bends[0] - s).max(0.))
    } else {
        (STOPS[g.next], (play.route.at[g.next] - s).max(0.))
    }
}
fn served(play: &Play) -> (usize, usize) {
    let active = &play.game.done[if play.game.practice { 2 } else { 0 }..];
    (active.iter().filter(|v| **v).count(), active.len())
}
fn results_visible(play: &Play) -> bool {
    play.game.finished && !play.keys.paused
}
#[cfg(test)]
mod tests {
    use super::*;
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
        let (place, gap) = next_target(&p);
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
