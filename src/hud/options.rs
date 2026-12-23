// SPDX-License-Identifier: AGPL-3.0-or-later
use super::super::{
    menu::{Action, BUSES, Field, LINES, Line, Menu, PROFILES, Page, Row, SCALES},
    render::Quality,
};
use super::*;

const WIDTH: f32 = 452.;
const HEIGHT: f32 = 672.;
const INNER: f32 = WIDTH - 48.;
const INK: C = C::from_rgb(10, 25, 38);
const TILE: C = C::from_rgb(32, 48, 65);
const HOVER: C = C::from_rgb(46, 69, 89);

pub(super) fn screen_scale([w, h]: [u32; 2]) -> f32 {
    (w as f32 / 1280.).min(h as f32 / 720.)
}

// Positionen für Maus, Touch und Darstellung verwenden immer denselben Maßstab.
struct Layout {
    ultra: bool,
    card: Rect,
    pause: Rect,
}
impl Layout {
    fn new(w: f32, h: f32) -> Self {
        Self {
            ultra: false,
            card: Rect::from_min_size(
                pos2(w - WIDTH - 24., (h - HEIGHT) / 2.),
                vec2(WIDTH, HEIGHT),
            ),
            pause: Rect::from_min_size(pos2(w - 267., 29.), vec2(63., 63.)),
        }
    }

    fn rect(&self, x: f32, y: f32, width: f32, height: f32) -> Rect {
        Rect::from_min_size(self.card.min + vec2(x, y), vec2(width, height))
    }

    fn bounds(&self, action: Action) -> Rect {
        let segment = |i: usize, n: usize, y| {
            let step = (INNER + 6.) / n as f32;
            self.rect(24. + i as f32 * step, y, step - 6., 46.)
        };
        match action {
            Action::Pause => self.pause,
            Action::Show(Page::Graphics) => segment(1, 4, 72.),
            Action::Show(Page::Details) => segment(2, 4, 72.),
            Action::Show(Page::Fleet) => segment(0, 4, 72.),
            Action::Show(Page::Help) => segment(3, 4, 72.),
            Action::SteeringAssist => self.rect(24., 414., INNER, 61.),
            Action::BrakeAssist => self.rect(24., 481., INNER, 61.),
            Action::StartTrip => self.rect(24., 348., INNER, 50.),
            Action::SelectLine(line) => segment(line as usize, LINES.len(), 255.),
            Action::SetBus(kind) => {
                segment(BUSES.iter().position(|v| *v == kind).unwrap(), 2, 160.)
            }
            Action::Detail(c) => segment(
                c.index(),
                c.field().choices().len(),
                if self.ultra {
                    145. + 49. * c.field() as usize as f32
                } else {
                    164. + 86. * c.field() as usize as f32
                },
            )
            .shrink2(vec2(0., if self.ultra { 9. } else { 0. })),
            Action::ResetDetails => self.rect(24., 491., 254., 50.),
            Action::SetQuality(q) => segment(
                PROFILES.iter().position(|v| *v == q).unwrap(),
                PROFILES.len(),
                164.,
            ),
            Action::SetScale(s) => segment(SCALES.iter().position(|v| *v == s).unwrap(), 4, 282.),
            Action::Dlss => self.rect(24., 341., INNER, 66.),
            Action::Fps => self.rect(24., 412., INNER, 61.),
            Action::Continue | Action::Cancel => self.rect(24., 564., 254., 54.),
            Action::Show(Page::Quit) | Action::Exit => self.rect(288., 564., 140., 54.),
        }
    }
    fn close(&self) -> Rect {
        self.rect(WIDTH - 62., 13., 44., 44.)
    }

    fn hit(&self, play: &Play, pt: Pos2) -> Option<Action> {
        use Action::*;
        let m = &play.menu;
        if !play.keys.paused {
            return self.pause.contains(pt).then_some(Pause);
        }
        let over = |a| self.bounds(a).contains(pt);
        if m.page == Page::Quit {
            return if self.close().contains(pt) || over(Cancel) {
                Some(Cancel)
            } else {
                over(Exit).then_some(Exit)
            };
        }
        if self.close().contains(pt) {
            return Some(Continue);
        }
        let common = [
            Show(Page::Graphics),
            Show(Page::Details),
            Show(Page::Fleet),
            Show(Page::Help),
            Continue,
            Show(Page::Quit),
        ];
        if let Some(action) = common.into_iter().find(|&a| over(a)) {
            return Some(action);
        }
        if m.page == Page::Fleet {
            return BUSES
                .into_iter()
                .map(SetBus)
                .chain(LINES.into_iter().map(SelectLine))
                .chain([StartTrip, SteeringAssist, BrakeAssist])
                .find(|&action| over(action));
        }
        if m.page == Page::Details {
            return Field::ALL
                .into_iter()
                .filter(|f| f.visible(m.quality()) && f.enabled(m.settings.dlss))
                .flat_map(|f| f.choices())
                .map(|&(c, _)| Detail(c))
                .chain([ResetDetails])
                .find(|&action| over(action));
        }
        if m.page != Page::Graphics {
            return None;
        }
        PROFILES
            .into_iter()
            .map(SetQuality)
            .chain(
                SCALES
                    .into_iter()
                    .filter(|_| !m.settings.dlss)
                    .map(SetScale),
            )
            .chain((m.dlss_available || m.settings.dlss).then_some(Dlss))
            .chain([Fps])
            .find(|&a| over(a))
    }
}

pub fn hit(play: &Play, size: [u32; 2], position: glam::Vec2) -> Option<Action> {
    if size.contains(&0) {
        return None;
    }
    let scale = screen_scale(size);
    let point = position / scale;
    Layout {
        ultra: play.menu.quality() == Quality::Ultra,
        ..Layout::new(size[0] as f32 / scale, size[1] as f32 / scale)
    }
    .hit(play, pos2(point.x, point.y))
}

pub(super) fn during_drive(p: &Painter, play: &Play, w: f32, h: f32) {
    let m = &play.menu;
    let r = Layout::new(w, h).pause;
    panel(p, r, 14);
    if m.hover == Some(Action::Pause) {
        p.rect_filled(r, 14, HOVER);
    }
    for dx in [-6., 6.] {
        p.rect_filled(
            Rect::from_center_size(r.center() + vec2(dx, 0.), vec2(6., 23.)),
            2,
            WHITE,
        );
    }
    if m.settings.fps {
        let r = Rect::from_min_size(pos2(24., 109.), vec2(112., 32.));
        panel(p, r, 9);
        center(p, r.center().x, r.center().y, fps(m), 16., TURQUOISE);
    }
    if m.toast > 0. {
        let y = if cfg!(target_os = "android") {
            h - 160.
        } else {
            h - 90.
        };
        let r = Rect::from_center_size(pos2(w * 0.5, y), vec2(324., 38.));
        panel(p, r, 12);
        center(
            p,
            r.center().x,
            r.center().y,
            format!(
                "Grafik   ·   {:?}    {} × {}",
                m.quality(),
                m.internal[0],
                m.internal[1]
            ),
            17.,
            TURQUOISE,
        );
    }
}

fn edge_status(m: &Menu, samples: u32) -> &'static str {
    if m.metalfx {
        return "Durch MetalFX geregelt";
    }
    match (m.dlss_active, m.settings.dlss, samples) {
        (true, _, _) => "Durch DLSS geregelt",
        (false, true, 4) => "DLSS inaktiv · 4× MSAA",
        (false, true, _) => "DLSS inaktiv · Aus",
        (false, false, 4) => "4× MSAA",
        (false, false, _) => "Aus",
    }
}

fn fps(m: &Menu) -> String {
    m.fps
        .map_or_else(|| "– FPS".to_owned(), |v| format!("{v} FPS"))
}

struct Options<'a> {
    p: &'a Painter,
    play: &'a Play,
    layout: Layout,
}

fn bus_name(kind: oeffi_arcade::drive::BusType) -> &'static str {
    use oeffi_arcade::drive::BusType;
    match kind {
        BusType::Solo => "Solobus",
        BusType::Articulated => "Gelenkbus",
    }
}

impl Options<'_> {
    fn label(&self, y: f32, msg: &str, size: f32, color: C) {
        let pt = self.layout.card.min + vec2(24., y);
        left(self.p, pt.x, pt.y, msg, size, color);
    }
    fn border(&self, r: Rect, active: bool) {
        if active {
            self.p
                .rect_stroke(r.expand(3.), 12, (2., WHITE), egui::StrokeKind::Inside);
        }
    }
    fn choice(&self, action: Action, label: &str, selected: bool, focused: bool, enabled: bool) {
        let r = self.layout.bounds(action);
        let hover = self.play.menu.hover == Some(action);
        let (bg, fg) = if !enabled {
            (TILE, C::from_gray(135))
        } else if selected {
            (TURQUOISE, INK)
        } else if hover {
            (HOVER, WHITE)
        } else {
            (TILE, SOFT)
        };
        self.p.rect_filled(r, 9, bg);
        self.border(r, focused || hover);
        if let Action::SelectLine(line) = action {
            let destination = match line {
                Line::Hauptbahnhof => "Hauptbahnhof",
                Line::Essling => "Schippanisiedl.",
                Line::Wegmayersiedlung => "Wegmayersiedl.",
                Line::Seestadt => "Seestadt",
            };
            center(self.p, r.center().x, r.center().y - 8., label, 18., fg);
            center(
                self.p,
                r.center().x,
                r.center().y + 11.,
                destination,
                12.,
                fg,
            );
            return;
        }
        center(
            self.p,
            r.center().x,
            r.center().y,
            label,
            if r.width() < 90. { 16. } else { 18. },
            fg,
        );
    }
    fn toggle(
        &self,
        action: Action,
        name: &str,
        desc: &str,
        active: bool,
        row: Row,
        enabled: bool,
    ) {
        let r = self.layout.bounds(action);
        let m = &self.play.menu;
        let hover = m.hover == Some(action);
        if hover || m.row == row {
            self.p.rect_filled(r, 9, if hover { HOVER } else { TILE });
        }
        self.border(r, enabled && m.row == row);
        let x = r.left() + 12.;
        let y = r.center().y;
        left(
            self.p,
            x,
            y - 10.,
            name,
            18.,
            if enabled { WHITE } else { SOFT },
        );
        left(self.p, x, y + 12., desc, 14., SOFT);
        let toggle = Rect::from_center_size(pos2(r.right() - 38., y), vec2(48., 27.));
        self.p.rect_filled(
            toggle,
            14,
            if active {
                TURQUOISE
            } else {
                C::from_rgb(69, 87, 104)
            },
        );
        self.p.circle_filled(
            toggle.center() + vec2(if active { 10. } else { -10. }, 0.),
            10.,
            if active {
                INK
            } else if enabled {
                WHITE
            } else {
                C::from_gray(145)
            },
        );
    }

    fn fleet(&self) {
        use oeffi_arcade::drive::BusType;
        let m = &self.play.menu;
        self.label(140., "Bus", 19., WHITE);
        for kind in BUSES {
            let selected = kind == m.settings.bus;
            let name = match kind {
                BusType::Articulated => "Gelenkbus · 18 m",
                BusType::Solo => "Solobus · 12 m",
            };
            self.choice(
                Action::SetBus(kind),
                name,
                selected,
                selected && m.row == Row::Bus,
                true,
            );
        }
        self.label(235., "Strecke", 19., WHITE);
        for line in LINES {
            let selected = line == m.selected_line;
            self.choice(
                Action::SelectLine(line),
                line.number(),
                selected,
                selected && m.row == Row::Line,
                true,
            );
        }
        let number = m.selected_line.number();
        let segment = match m.selected_line {
            Line::Hauptbahnhof => "Skodagasse – Hauptbahnhof · 5,17 km",
            Line::Essling => "Aspernstraße – Schippanisiedlung · 7,73 km",
            Line::Wegmayersiedlung => "Seestadt – Wegmayersiedlung · 4,38 km",
            Line::Seestadt => "Wegmayersiedlung – Seestadt · 4,82 km",
        };
        self.label(
            324.,
            &format!("{segment} · {} Halte", m.selected_line.stop_count()),
            15.,
            SOFT,
        );
        let changed =
            m.selected_line != self.play.route.service || m.settings.bus != self.play.game.bus.kind;
        let start = format!("{number} mit {} neu starten", bus_name(m.settings.bus));
        self.choice(
            Action::StartTrip,
            &start,
            changed,
            m.row == Row::Start,
            true,
        );
        self.toggle(
            Action::SteeringAssist,
            "Lenkhilfe",
            "Folgt der Linie, wenn du nicht lenkst",
            m.settings.steering_assist,
            Row::SteeringAssist,
            true,
        );
        self.toggle(
            Action::BrakeAssist,
            "Bremshilfe",
            "Bremst vor Kurven und Haltestellen",
            m.settings.brake_assist,
            Row::BrakeAssist,
            true,
        );
    }

    fn graphics(&self) {
        let m = &self.play.menu;
        let s = m.settings;
        self.label(145., "Grafikprofil", 18., WHITE);
        for q in PROFILES {
            let selected = m.quality() == q;
            self.choice(
                Action::SetQuality(q),
                &format!("{q:?}"),
                selected,
                selected && m.row == Row::Quality,
                true,
            );
        }
        self.label(
            230.,
            match m.quality() {
                _ if s.details != Default::default() => {
                    "Individuelle Einstellungen unter „Details“"
                }
                Quality::Tablet if m.quality().adaptive_city() => {
                    "Automatische Details für Häuser und Bäume"
                }
                Quality::Tablet => "Weniger Details für schwächere Geräte",
                Quality::Mittel => "Detaillierte Fassaden und einfachere Schatten",
                Quality::Ultra => "Feine Oberflächen, Modelldetails und Partikel",
                Quality::Hoch => "Spiegelungen, feine Schatten und Lichtschein",
            },
            15.,
            SOFT,
        );
        self.label(263., "3D-Auflösung", 18., WHITE);
        let at = self.layout.card.min + vec2(WIDTH - 24., 263.);
        text(
            self.p,
            at,
            Align2::RIGHT_CENTER,
            if m.metalfx {
                "MetalFX Temporal"
            } else if m.dlss_active {
                "Durch DLSS geregelt"
            } else if s.dlss {
                "DLSS inaktiv"
            } else {
                "Anteil am Profil"
            },
            14.,
            SOFT,
        );
        for (scale, name) in SCALES.into_iter().zip(["Auto", "100 %", "85 %", "70 %"]) {
            let active = s.scale == scale && !s.dlss;
            self.choice(
                Action::SetScale(scale),
                name,
                active,
                active && m.row == Row::Scale,
                !s.dlss,
            );
        }
        if cfg!(any(target_os = "macos", target_os = "android")) {
            let r = self.layout.bounds(Action::Dlss);
            let mode = if m.rays {
                "Hardware-Raytracing"
            } else if s.details.resolve(m.quality()).mirror == 0 {
                "Spiegelungen aus"
            } else {
                "Planare Spiegelungen"
            };
            left(
                self.p,
                r.left() + 12.,
                r.center().y - 10.,
                if cfg!(target_os = "android") {
                    "Android Vulkan"
                } else {
                    "Apple Metal"
                },
                18.,
                WHITE,
            );
            let samples = s.details.resolve(m.quality()).samples;
            let edges = if samples == 1 && !m.metalfx {
                "Kantenglättung aus"
            } else {
                edge_status(m, samples)
            };
            left(
                self.p,
                r.left() + 12.,
                r.center().y + 12.,
                format!("{mode} · {edges}"),
                14.,
                SOFT,
            );
        } else {
            let desc = if m.dlss_active {
                "Quality · Profil Hoch"
            } else if s.dlss {
                "Inaktiv · Fenster oder Gerät prüfen"
            } else if !m.dlss_available {
                "Auf diesem System nicht verfügbar"
            } else if m.quality() != Quality::Hoch {
                "Wechselt beim Einschalten auf Hoch"
            } else {
                "Rekonstruiert Details aus mehreren Bildern"
            };
            self.toggle(
                Action::Dlss,
                "NVIDIA DLSS",
                desc,
                s.dlss,
                Row::Dlss,
                m.dlss_available || s.dlss,
            );
        }
        self.toggle(
            Action::Fps,
            "Bildrate anzeigen",
            "FPS auch während der Fahrt einblenden",
            s.fps,
            Row::Fps,
            true,
        );
        let r = self.layout.rect(24., 488., INNER, 58.);
        self.p.rect_filled(r, 9, C::from_rgb(7, 17, 28));
        left(
            self.p,
            r.left() + 14.,
            r.center().y - 10.,
            "INTERNE AUFLÖSUNG",
            12.,
            SOFT,
        );
        left(
            self.p,
            r.left() + 14.,
            r.center().y + 10.,
            format!("{} × {} px", m.internal[0], m.internal[1]),
            17.,
            WHITE,
        );
        text(
            self.p,
            r.right_center() - vec2(15., 0.),
            Align2::RIGHT_CENTER,
            fps(m),
            20.,
            TURQUOISE,
        );
    }

    fn details(&self) {
        let m = &self.play.menu;
        let d = m.settings.details;
        let fx = m.active.unwrap_or_else(|| d.resolve(m.quality()));
        for field in Field::ALL.into_iter().filter(|f| f.visible(m.quality())) {
            let state = |on: bool| {
                if on {
                    "Ein".to_owned()
                } else {
                    "Aus".to_owned()
                }
            };
            let enabled = field.enabled(m.settings.dlss);
            let (label, value) = match field {
                Field::Relief => ("Shaderdetails", state(fx.relief)),
                Field::Particles => ("Partikel", state(fx.particles)),
                Field::Models => ("Modelldetails", state(fx.models)),
                Field::Shadow => (
                    "Schatten",
                    if fx.shadow == 0 && fx.contact_shadows {
                        "Kontaktschatten".into()
                    } else if fx.shadow == 0 {
                        "Aus".into()
                    } else {
                        format!("{} × {} px", fx.shadow, fx.shadow)
                    },
                ),
                Field::Mirror => (
                    "Spiegelungen",
                    fx.mirror_size(m.internal)
                        .map_or_else(|| "Aus".into(), |[w, h]| format!("{w} × {h} px")),
                ),
                Field::Edges => ("Kantenglättung", edge_status(m, fx.samples).to_owned()),
                Field::Range
                    if cfg!(target_os = "android")
                        && m.quality() == Quality::Tablet
                        && d.distance.is_none() =>
                {
                    ("Sichtweite", "Auto · 240–400 m".into())
                }
                Field::Range => ("Sichtweite", format!("{} m", fx.distance)),
            };
            let y = if self.layout.ultra {
                143. + 49. * field as usize as f32
            } else {
                145. + 86. * field as usize as f32
            };
            self.label(y, label, if self.layout.ultra { 15. } else { 18. }, WHITE);
            text(
                self.p,
                self.layout.card.min + vec2(WIDTH - 24., y),
                Align2::RIGHT_CENTER,
                value,
                15.,
                SOFT,
            );
            for &(choice, name) in field.choices() {
                let selected = enabled && choice == field.selected(d);
                self.choice(
                    Action::Detail(choice),
                    name,
                    selected,
                    selected && m.row == Row::Detail(field),
                    enabled,
                );
            }
        }
        self.choice(
            Action::ResetDetails,
            "Details zurücksetzen",
            false,
            m.row == Row::ResetDetails,
            true,
        );
        let corner = self.layout.card.min + vec2(WIDTH - 24., 516.);
        text(
            self.p,
            corner - vec2(0., 11.),
            Align2::RIGHT_CENTER,
            format!("Profil {:?}", m.quality()),
            15.,
            SOFT,
        );
        text(
            self.p,
            corner + vec2(0., 11.),
            Align2::RIGHT_CENTER,
            fps(m),
            18.,
            TURQUOISE,
        );
    }

    fn help(&self) {
        let pad = self.play.keys.pad;
        let desktop = [
            ("Gas und Bremse", "RT / LT", "W / S"),
            ("Rückwärts", "LT halten", "S halten"),
            ("Lenken", "Linker Stick", "A / D"),
            ("Umsehen", "Rechter Stick", "Maus ziehen"),
            ("Kamera", "Y", "C"),
            ("Gang wechseln", "X", "Q"),
            ("Türen bedienen", "A", "Leertaste"),
            ("Türmodus", "RB", "T"),
            ("Hupe", "B", "H"),
            ("Grafik wechseln", "LB", "F3"),
            ("Fahrt neu starten", "Ansicht", "R"),
            ("Kurve / ganze Fahrt", "Kreuz links / rechts", "1 / 2"),
        ];
        let mobile = [
            ("Lenken", "Lenkrad links drehen"),
            ("Gas und Bremse", "Pedal rechts halten"),
            ("Rückwärts", "Bremse im Stand halten"),
            ("Umsehen", "Im Fahrbild ziehen"),
            ("Ansicht wechseln", "Kamera"),
            ("Türmodus wechseln", "Türen auto / manuell"),
            ("Türen bedienen", "Türen"),
            ("Neue Fahrt", "Nach der Auswertung wählen"),
        ];
        let rows = desktop.map(|(action, button, key)| (action, if pad { button } else { key }));
        let (rows, step) = if cfg!(target_os = "android") {
            (&mobile[..], 42.)
        } else {
            (&rows[..], 28.)
        };
        let corner = self.layout.card.min;
        for (i, &(action, key)) in rows.iter().enumerate() {
            let y = 148. + i as f32 * step;
            self.label(y, action, 16., SOFT);
            text(
                self.p,
                corner + vec2(WIDTH - 24., y),
                Align2::RIGHT_CENTER,
                key,
                16.,
                WHITE,
            );
        }
        self.label(
            487.,
            if cfg!(target_os = "android") {
                "Lenken und Gas geben geht gleichzeitig."
            } else if self.play.keys.silent {
                "M   Ton aus"
            } else {
                "M   Ton an"
            },
            15.,
            GOLD,
        );
        self.label(
            516.,
            "Datenquelle Stadt Wien – data.wien.gv.at  ·  CC BY 4.0",
            12.,
            SOFT,
        );
        self.label(
            534.,
            "© OpenStreetMap-Mitwirkende  ·  openstreetmap.org/copyright",
            12.,
            SOFT,
        );
    }

    fn draw(&self) {
        let p = self.p;
        let m = &self.play.menu;
        let r = self.layout.card;
        p.rect_filled(r.expand(4.), 22, C::from_black_alpha(42));
        p.rect_filled(r, 19, C::from_rgba_unmultiplied(11, 22, 36, 249));
        p.rect_stroke(
            r,
            19,
            (1., C::from_white_alpha(55)),
            egui::StrokeKind::Inside,
        );
        self.label(
            36.,
            if m.page == Page::Fleet {
                "Bus und Strecke"
            } else {
                "Optionen"
            },
            28.,
            WHITE,
        );
        let cross = self.layout.close().center();
        for sy in [-1., 1.] {
            let v = vec2(8., 8. * sy);
            p.line_segment([cross - v, cross + v], (2., SOFT));
        }
        let quit = m.page == Page::Quit;
        if quit {
            self.label(263., "Spiel beenden?", 28., WHITE);
            self.label(306., "Die aktuelle Fahrt geht dabei verloren.", 18., SOFT);
            self.label(336., "Deine Grafikoptionen bleiben erhalten.", 17., SOFT);
        } else {
            for (page, name) in [
                (Page::Fleet, "Fahrt"),
                (Page::Graphics, "Grafik"),
                (Page::Details, "Details"),
                (Page::Help, "Steuerung"),
            ] {
                let b = self.layout.bounds(Action::Show(page));
                let active = m.page == page;
                let hovered = m.hover == Some(Action::Show(page));
                if hovered {
                    p.rect_filled(b, 8, TILE);
                }
                center(
                    p,
                    b.center().x,
                    b.center().y - 2.,
                    name,
                    18.,
                    if active { TURQUOISE } else { SOFT },
                );
                p.line_segment(
                    [b.left_bottom(), b.right_bottom()],
                    if active { (3., TURQUOISE) } else { (1., HOVER) },
                );
            }
            if m.page == Page::Graphics {
                self.graphics();
            } else if m.page == Page::Details {
                self.details();
            } else if m.page == Page::Fleet {
                self.fleet();
            } else {
                self.help();
            }
        }
        let resume = if self.play.game.finished {
            "Zur Auswertung"
        } else if m.page == Page::Fleet {
            &format!(
                "Weiter · {} · {}",
                self.play.route.line(),
                bus_name(self.play.game.bus.kind)
            )
        } else {
            "Weiterfahren"
        };
        for (action, row, label) in [
            (
                if quit {
                    Action::Cancel
                } else {
                    Action::Continue
                },
                Row::Continue,
                if quit { "Abbrechen" } else { resume },
            ),
            (
                if quit {
                    Action::Exit
                } else {
                    Action::Show(Page::Quit)
                },
                Row::Quit,
                "Beenden",
            ),
        ] {
            let b = self.layout.bounds(action);
            let hover = m.hover == Some(action);
            let bg = if row == Row::Continue {
                if hover { C::from_rgb(247, 45, 72) } else { RED }
            } else if hover {
                HOVER
            } else {
                TILE
            };
            p.rect_filled(b, 10, bg);
            self.border(b, m.row == row);
            center(p, b.center().x, b.center().y, label, 18., WHITE);
        }
        let hint = if m.save_failed {
            "Speichern fehlgeschlagen · gilt für diese Fahrt"
        } else if cfg!(target_os = "android") {
            "Zum Auswählen antippen"
        } else if self.play.keys.pad {
            "Steuerkreuz   Ändern     A   Wählen     B   Zurück     RB   Tab"
        } else {
            "Pfeile   Ändern     Enter   Wählen     Esc   Zurück     Tab   Seite"
        };
        center(
            p,
            r.center().x,
            r.top() + 644.,
            hint,
            14.,
            if m.save_failed { GOLD } else { SOFT },
        );
    }
}

pub(super) fn paint(p: &Painter, play: &Play, w: f32, h: f32) {
    let layout = Layout {
        ultra: play.menu.quality() == Quality::Ultra,
        ..Layout::new(w, h)
    };
    let s = play.route.project(play.game.bus.pos).0;
    stop_badge(p, play, "FAHRT PAUSIERT", next_target(play, s).0);
    Options { p, play, layout }.draw();
}

#[test]
fn edge_status_follows_actual_dlss_after_resize() {
    let mut m = Menu::default();
    m.settings.dlss = true;
    m.dlss_active = true;
    assert_eq!(edge_status(&m, 4), "Durch DLSS geregelt");
    m.dlss_active = false;
    assert_eq!(edge_status(&m, 4), "DLSS inaktiv · 4× MSAA");
    assert_eq!(edge_status(&m, 1), "DLSS inaktiv · Aus");
    m.settings.dlss = false;
    m.metalfx = true;
    assert_eq!(edge_status(&m, 4), "Durch MetalFX geregelt");
}
