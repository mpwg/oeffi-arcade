// SPDX-License-Identifier: AGPL-3.0-or-later
//! OEFFI_BENCH=hoch OEFFI_BENCH_SIZE=1280x720 cargo test --release --locked \
//!     --bin oeffi-arcade benchmark::reference_drive -- --ignored --exact --nocapture
//!
//! OEFFI_STATION_CAPTURES=/tmp/oeffi-halte cargo test --release --locked \
//!     --bin oeffi-arcade benchmark::station_captures -- --ignored --exact --nocapture
//!
//! Für Stationsbilder und Film wählen OEFFI_STORY=42 und OEFFI_MANUAL_DOORS=1
//! eine feste zweite Besetzung und manuelle Türbefehle der Probefahrt.

use crate::{
    Play,
    render::{Gpu, Quality, Renderer},
    support::input_for,
};
use anyhow::{Context, Result, bail, ensure};
use std::{env, time::Instant};

const WARMUP: usize = 8;
const SAMPLES: usize = 60;

#[test]
#[ignore = "misst die Bildzeiten einer Referenzfahrt mit der GPU"]
fn reference_drive() -> Result<()> {
    let profile = env::var_os("OEFFI_BENCH").unwrap_or_else(|| "hoch".into());
    let (quality, dlss) = match profile.to_str() {
        Some("ultra") => (Quality::Ultra, false),
        Some("hoch" | "metalfx" | "rays") => (Quality::Hoch, false),
        Some("mittel") => (Quality::Mittel, false),
        Some("tablet") => (Quality::Tablet, false),
        Some("dlss") => (Quality::Hoch, true),
        _ => bail!("OEFFI_BENCH erwartet ultra, hoch, mittel, tablet, rays, metalfx oder dlss"),
    };
    let size = env::var_os("OEFFI_BENCH_SIZE").unwrap_or_else(|| "1280x720".into());
    let (w, h) = size
        .to_str()
        .and_then(|s| s.split_once('x'))
        .context("OEFFI_BENCH_SIZE erwartet Breite x Höhe, z. B. 1920x1080")?;
    let size = [
        w.parse().context("Ungültige Breite")?,
        h.parse().context("Ungültige Höhe")?,
    ];
    ensure!(!size.contains(&0), "Breite und Höhe müssen positiv sein");

    let mut play = Play::line(false, true);
    let gpu = Gpu::new(dlss);
    let mut gfx = Renderer::for_route(&gpu, None, size, &play.route, Some(quality))?;
    #[cfg(target_os = "macos")]
    if profile == "rays" {
        gfx.enable_rays(&play.route);
    }
    ensure!(profile != "rays" || gfx.tracing(), "Raytracing fehlt");
    let fx = profile == "metalfx";
    if fx {
        gfx.scale_world(0.75, true);
        ensure!(gfx.temporal_active(), "MetalFX ist nicht aktiv");
    }
    ensure!(!dlss || gfx.dlss_active(), "DLSS ist nicht aktiv");
    let image = gfx.canvas();
    let view = image.create_view(&Default::default());
    let [width, height] = gfx.size;
    let dlss_status = if gfx.dlss_active() { "an" } else { "aus" };
    println!("{quality:?} · DLSS {dlss_status} · {width}×{height} · ohne VSync, mit GPU-Wartezeit");

    let stop = play.route.practice_start();
    let bends = &play.route.bends;
    let left = bends.partition_point(|&s| s <= play.route.at[stop]);
    let sections = [
        ("Skodagasse", Some(bends[0])),
        ("Halt Neubaugasse", None),
        ("Linkskurve Schadekgasse", Some(bends[left])),
        ("Rechtskurve Kaunitzgasse", Some(bends[left + 1])),
        ("Pilgramgasse", Some(play.route.at[9] - 18.)),
        ("Zufahrt Hauptbahnhof", bends.last().copied()),
    ];
    let mut times = Vec::with_capacity(sections.len() * SAMPLES);
    let mut total = Vec::with_capacity(times.capacity());
    for (index, (name, bend)) in sections.into_iter().enumerate() {
        // Bei rund 3,8 m/s liegt der Scheitelpunkt etwa in der Mitte der Messung.
        while match bend {
            Some(s) => play.route.project(play.game.bus.pos).0 < s - 2.4,
            None => play.game.next != stop || play.game.boarding().is_none(),
        } {
            advance(&mut play);
        }

        if let Some(dir) = env::var_os("OEFFI_BENCH_CAPTURES") {
            std::fs::create_dir_all(&dir)?;
            for (cockpit, camera) in [(true, "cockpit"), (false, "aussen")] {
                play.keys.cockpit = cockpit;
                let path = std::path::Path::new(&dir).join(format!("{index:02}-{camera}.png"));
                println!(
                    "{name} · {camera} · {:.2} m · Auge {:.2} · Ziel {:.2}",
                    play.game.travel,
                    play.viewpoint().eye,
                    play.viewpoint().target
                );
                let encoder = play.draw(&mut gfx, &view);
                gfx.save(
                    encoder,
                    &image,
                    path.to_str().context("Ungültiger Aufnahmepfad")?,
                )?;
            }
        }
        let first = times.len();
        for i in 0..WARMUP + SAMPLES {
            let tick = Instant::now();
            advance(&mut play);
            let start = Instant::now();
            let encoder = play.draw(&mut gfx, &view);
            gfx.queue.submit([encoder.finish()]);
            gfx.device.poll(wgpu::PollType::wait_indefinitely())?;
            let elapsed = start.elapsed();
            if i >= WARMUP {
                total.push(tick.elapsed().as_secs_f64() * 1000.);
                times.push(elapsed.as_secs_f64() * 1000.);
            }
        }
        ensure!(!dlss || gfx.dlss_active(), "DLSS bei {name} ausgefallen");
        ensure!(
            !fx || gfx.temporal_active(),
            "MetalFX bei {name} ausgefallen"
        );
        ensure!(profile != "rays" || gfx.tracing(), "Raytracing ausgefallen");
        report(name, &mut times[first..]);
        report("mit Simulation", &mut total[first..]);
    }

    while !play.game.finished {
        advance(&mut play);
    }
    assert_eq!(play.game.done, [true; 18], "Halt verpasst");
    assert_eq!(play.game.bend_points, 20 * 150);
    assert_eq!(play.game.combo, 37);
    println!(
        "Ziel · {} Punkte · Kombo {} · {:.2} m",
        play.game.score, play.game.combo, play.game.travel
    );
    report("Gesamt", &mut times);
    report("mit Simulation", &mut total);
    Ok(())
}

fn capture_play() -> Result<Play> {
    let manual = env::var_os("OEFFI_MANUAL_DOORS");
    let story = env::var_os("OEFFI_STORY");
    capture_settings(manual.as_deref(), story.as_deref())
}

fn capture_settings(
    manual: Option<&std::ffi::OsStr>,
    story: Option<&std::ffi::OsStr>,
) -> Result<Play> {
    let auto = match manual.map(|s| s.to_string_lossy()).as_deref() {
        None | Some("0") => true,
        Some("1") => false,
        _ => bail!("OEFFI_MANUAL_DOORS erwartet 0 oder 1"),
    };
    let mut play = Play::line(false, auto);
    if let Some(seed) = story {
        let seed = seed
            .to_string_lossy()
            .parse()
            .context("OEFFI_STORY erwartet eine ganze Zahl ab 0")?;
        play.stories = oeffi_arcade::life::Stories::new(&play.route, &play.game, seed);
    }
    Ok(play)
}

#[test]
#[ignore = "fotografiert Anfahrt und Fahrgastwechsel an allen 18 Halten mit der GPU"]
fn station_captures() -> Result<()> {
    let dir = env::var_os("OEFFI_STATION_CAPTURES")
        .filter(|s| !s.is_empty())
        .map(std::path::PathBuf::from)
        .context("OEFFI_STATION_CAPTURES muss ein Zielverzeichnis angeben")?;
    std::fs::create_dir_all(&dir)?;

    let mut play = capture_play()?;
    let stretches = env::var_os("OEFFI_STRETCHES").is_some();
    assert_eq!(play.route.at.len(), 18);
    // Jede Ansicht ist ein Einzelbild ohne temporale Rekonstruktion.
    let gpu = Gpu::new(false);
    let mut gfx = Renderer::for_route(&gpu, None, [1280, 720], &play.route, Some(Quality::Hoch))?;
    ensure!(
        !gfx.dlss_active(),
        "Die Haltestellenfotos benötigen ausgeschaltetes DLSS"
    );
    let image = gfx.canvas();
    let view = image.create_view(&Default::default());
    station_views(&mut play, stretches, |play, phase| {
        let stop = play.game.next;
        println!(
            "{:02} · {} · {phase} · {:.2} m",
            stop + 1,
            play.route.names[stop],
            play.route.project(play.game.bus.pos).0
        );
        for (cockpit, camera) in [(true, "cockpit"), (false, "aussen")] {
            play.keys.cockpit = cockpit;
            let path = dir.join(format!("{:02}-{phase}-{camera}.png", stop + 1));
            let encoder = play.draw(&mut gfx, &view);
            gfx.save(
                encoder,
                &image,
                path.to_str().context("Ungültiger Aufnahmepfad")?,
            )?;
        }
        Ok(())
    })
}

fn station_views(
    play: &mut Play,
    stretches: bool,
    mut capture: impl FnMut(&mut Play, &str) -> Result<()>,
) -> Result<()> {
    for stop in 0..play.route.at.len() {
        if stretches && stop > 0 {
            let middle = (play.route.at[stop - 1] + play.route.at[stop]) * 0.5;
            while play.route.project(play.game.bus.pos).0 < middle {
                advance(play);
            }
            assert_eq!(play.game.next, stop);
            capture(play, "strecke")?;
        }
        // Am ersten Halt beginnt die Fahrt bereits in der Haltezone.
        let target = play.route.at[stop] - 25.;
        while play.route.project(play.game.bus.pos).0 < target {
            advance(play);
        }
        assert_eq!(play.game.next, stop);
        assert!(play.game.boarding().is_none());
        capture(play, "anfahrt")?;

        // Auch am Hauptbahnhof vor dem Schließen der Türen aufnehmen.
        while play.game.next == stop && play.game.boarding().is_none_or(|t| t < 0.5) {
            advance(play);
        }
        assert_eq!(play.game.next, stop, "Halt {} verpasst", stop + 1);
        assert_eq!(play.game.door, 1.);
        capture(play, "halt")?;
    }
    while !play.game.finished {
        advance(play);
    }
    assert_eq!(play.game.done, [true; 18]);
    Ok(())
}

#[test]
fn station_views_include_every_exchange_in_both_door_modes() -> Result<()> {
    for (manual, story) in [("0", Some("42".as_ref())), ("1", None)] {
        let mut play = capture_settings(Some(manual.as_ref()), story)?;
        assert_eq!(play.game.auto, manual == "0");
        let mut served = 0;
        station_views(&mut play, true, |play, phase| {
            assert_eq!(play.game.next, served);
            if phase == "halt" {
                assert!(
                    play.game
                        .boarding()
                        .is_some_and(|t| (0.50..0.51).contains(&t))
                );
                assert_eq!(play.game.door, 1.);
                served += 1;
            } else {
                assert_eq!(play.game.door, 0.);
            }
            Ok(())
        })?;
        assert_eq!(served, 18);
        assert_eq!(play.game.door, 0.);
    }
    Ok(())
}

fn advance(play: &mut Play) {
    assert!(
        !play.game.finished && play.time < 1250.,
        "Referenzfahrt bei {:.1} m abgebrochen",
        play.game.travel
    );
    play.step(input_for(&play.game, &play.route), 1. / 60.);
    assert!(
        play.game.contact.is_none(),
        "Kontakt bei {:.2} m",
        play.game.travel
    );
}

fn report(name: &str, ms: &mut [f64]) {
    ms.sort_unstable_by(f64::total_cmp);
    let n = ms.len();
    let median = (ms[(n - 1) / 2] + ms[n / 2]) / 2.;
    let p99 = ms[(n * 99).div_ceil(100) - 1];
    let p95 = ms[(n * 95).div_ceil(100) - 1];
    println!(
        "{name} · {n} Bilder · Median {median:.2} ms · p95 {p95:.2} ms · p99 {p99:.2} ms · Maximum {:.2} ms",
        ms[n - 1]
    );
}

#[test]
#[ignore = "zeichnet sechs Abschnitte einer vollständigen Fahrt mit der GPU auf"]
fn neighbourhoods() -> Result<()> {
    let dir = env::var_os("OEFFI_FRAMES")
        .filter(|s| !s.is_empty())
        .map(std::path::PathBuf::from)
        .context("OEFFI_FRAMES muss ein Zielverzeichnis angeben")?;
    std::fs::create_dir_all(&dir)?;
    let mut play = capture_play()?;
    let gpu = Gpu::new(false);
    let mut gfx = Renderer::for_route(&gpu, None, [1280, 720], &play.route, Some(Quality::Hoch))?;
    let image = gfx.canvas();
    let view = image.create_view(&Default::default());
    film(&mut play, |play, frame| {
        let path = dir.join(format!("{frame:04}.png"));
        let encoder = play.draw(&mut gfx, &view);
        gfx.save(
            encoder,
            &image,
            path.to_str().context("Ungültiger Aufnahmepfad")?,
        )
    })
}

// Exakt 30 Bilder pro Spielsekunde. Die Simulation läuft zwischen den
// Ausschnitten ohne Zeitsprung weiter. Positive Offsets betreffen Abfahrten.
fn film(play: &mut Play, mut capture: impl FnMut(&mut Play, usize) -> Result<()>) -> Result<()> {
    let mut frame = 0;
    for (stop, offset, cockpit) in [
        (0, 0., false),
        (1, 3., true),
        (6, -6., false),
        (9, -18., true),
        (12, -22., false),
        (17, -10., false),
    ] {
        let start = play.route.at[stop] + offset;
        while play.route.project(play.game.bus.pos).0 < start && stop != 0 {
            advance(play);
        }
        assert_eq!(play.game.next, stop + usize::from(offset > 0.));
        play.keys.cockpit = cockpit;
        println!(
            "{} · {frame} · {:.2} m",
            play.route.names[stop], play.game.travel
        );
        for _ in 0..120 {
            capture(play, frame)?;
            frame += 1;
            for _ in 0..2 {
                if !play.game.finished {
                    advance(play);
                }
            }
        }
    }
    while !play.game.finished {
        advance(play);
    }
    assert_eq!(play.game.done, [true; 18]);
    assert_eq!(play.game.combo, 37);
    Ok(())
}

#[test]
fn film_crosses_both_tracks_after_serving_laudongasse_in_both_door_modes() -> Result<()> {
    for (manual, story) in [(None, None), (Some("1".as_ref()), Some("42".as_ref()))] {
        let mut play = capture_settings(manual, story)?;
        assert_eq!(play.game.auto, manual.is_none());
        let mut frames = 0;
        film(&mut play, |play, frame| {
            assert_eq!(frame, frames);
            frames += 1;
            if (120..240).contains(&frame) {
                assert!(play.keys.cockpit && play.game.done[1]);
                assert_eq!(play.game.next, 2);
                assert_eq!(play.game.door, 0.);
                let offset = play.route.project(play.game.bus.pos).0 - play.route.at[1];
                if frame == 120 {
                    assert!((3.0..3.2).contains(&offset) && play.game.bus.speed > 0.);
                }
                if frame == 239 {
                    // Die vier Schienen liegen rund 22 m nach dem Haltepunkt.
                    assert!(
                        offset > 26.,
                        "Gleise bei {offset:.2} m noch nicht überquert"
                    );
                }
            }
            Ok(())
        })?;
        assert_eq!(frames, 720);
    }
    Ok(())
}

#[cfg(target_os = "macos")]
#[test]
#[ignore = "Vergleicht einzelne Ultra-Effekte am gleichen Ort mit GPU-Wartezeit"]
fn ultra_costs() -> Result<()> {
    use crate::render::{Details, Reflections, Shadows};
    let mut play = Play::new(false, true);
    let mut gfx = Renderer::for_route(
        &Gpu::new(false),
        None,
        [3456, 2168],
        &play.route,
        Some(Quality::Ultra),
    )?;
    gfx.enable_rays(&play.route);
    ensure!(gfx.tracing(), "Raytracing fehlt");
    let image = gfx.canvas();
    let view = image.create_view(&Default::default());
    let all = Details::default();
    for (name, q, d) in [
        ("Hoch", Quality::Hoch, all),
        ("Ultra", Quality::Ultra, all),
        (
            "ohne Shaderdetails",
            Quality::Ultra,
            Details {
                relief: Some(false),
                ..all
            },
        ),
        (
            "ohne Partikel",
            Quality::Ultra,
            Details {
                particles: Some(false),
                ..all
            },
        ),
        (
            "ohne Modelldetails",
            Quality::Ultra,
            Details {
                models: Some(false),
                ..all
            },
        ),
        (
            "Schatten 2048",
            Quality::Ultra,
            Details {
                shadows: Some(Shadows::High),
                ..all
            },
        ),
        (
            "Spiegelungen 25 %",
            Quality::Ultra,
            Details {
                reflections: Some(Reflections::Quarter),
                ..all
            },
        ),
        ("Ultra erneut", Quality::Ultra, all),
    ] {
        gfx.apply_graphics(&play.route, q, false, d);
        let mut times = Vec::new();
        for i in 0..150 {
            play.time = i as f32 / 120.;
            let start = Instant::now();
            let encoder = play.draw(&mut gfx, &view);
            gfx.queue.submit([encoder.finish()]);
            gfx.device.poll(wgpu::PollType::wait_indefinitely())?;
            if i >= 30 {
                times.push(start.elapsed().as_secs_f64() * 1000.);
            }
        }
        report(name, &mut times);
    }
    Ok(())
}
