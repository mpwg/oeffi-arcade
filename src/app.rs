// SPDX-License-Identifier: AGPL-3.0-or-later
#[cfg(target_os = "android")]
mod android;
mod architecture;
mod assists;
#[cfg(test)]
mod benchmark;
mod controls;
mod hud;
#[cfg(not(target_os = "android"))]
mod measurement;
mod menu;
mod render;
mod settings;
mod world;

#[cfg(target_os = "android")]
use android::Window;
#[cfg(target_os = "android")]
pub use android::run_android;
use anyhow::Result;
#[cfg(not(target_os = "android"))]
use anyhow::ensure;
use controls::Controls;
#[cfg(not(target_os = "android"))]
use controls::Pad;
#[cfg(not(target_os = "android"))]
use glam::Vec2;
use oeffi_arcade::{
    game::Game,
    life::Stories,
    mesh::{forward, xyz},
    route::Route,
    vehicle,
};
use render::{FrameBudget, Gpu, Quality, Renderer, View};
use settings::{Scale, Settings};
use std::sync::Arc;
#[cfg(not(target_os = "android"))]
use std::time::Instant;
use winit::keyboard::KeyCode;
#[cfg(not(target_os = "android"))]
use winit::{
    application::ApplicationHandler,
    event::{MouseButton, WindowEvent},
    event_loop::{ActiveEventLoop, EventLoop},
    keyboard::PhysicalKey,
    window::{Window, WindowId},
};

struct Play {
    route: Route,
    route_changed: bool,
    game: Game,
    suspension: vehicle::Suspension,
    traffic: oeffi_arcade::life::Traffic,
    stories: Stories,
    keys: Controls,
    #[cfg(any(target_os = "android", test))]
    touches: hud::Touches,
    menu: menu::Menu,
    time: f32,
    brake: bool,
    throttle: f32,
}

impl Play {
    #[cfg(not(target_os = "android"))]
    fn new(practice: bool, auto: bool) -> Self {
        Self::on_route(Route::vienna(), practice, auto)
    }

    fn line(practice: bool, auto: bool) -> Self {
        Self::on_route(Route::full(), practice, auto)
    }

    fn on_route(route: Route, practice: bool, auto: bool) -> Self {
        let game = Game::new(&route, practice, auto);
        Self {
            stories: Stories::new(&route, &game, 0),
            route,
            route_changed: false,
            game,
            suspension: Default::default(),
            traffic: Default::default(),
            keys: Controls::default(),
            #[cfg(any(target_os = "android", test))]
            touches: hud::Touches::default(),
            menu: menu::Menu::default(),
            time: 0.,
            brake: false,
            throttle: 0.,
        }
    }
    #[cfg(not(target_os = "android"))]
    fn frame(&mut self, pad: Option<&mut Pad>, dt: f32) {
        if let Some(pad) = pad {
            for key in pad.update(&mut self.keys, dt) {
                self.key(key);
            }
        }
        self.tick(dt);
    }
    fn tick(&mut self, dt: f32) {
        let input = self.keys.read(&self.game, dt);
        if self.keys.paused || self.game.finished {
            return;
        }
        self.step(self.assisted(input), dt);
    }
    fn step(&mut self, input: oeffi_arcade::game::Input, dt: f32) {
        self.time += dt;
        self.brake = input.brake > 0.;
        self.throttle = input.throttle;
        self.traffic.step(&self.route, &self.game.bus, dt);
        let traffic = self.traffic.obstacles(&self.route);
        let previous_speed = self.game.bus.speed;
        self.game.step(&self.route, dt, input, &traffic);
        self.suspension
            .advance(previous_speed, &self.game.bus, self.game.wheel_travel, dt);
        self.stories.step(&self.route, &self.game, self.time);
        self.brake |= self.game.assisted_braking();
    }
    fn key(&mut self, key: KeyCode) {
        if self.menu_key(key) {
            return;
        }
        self.keys.press(key, &mut self.game, &self.route);
        if matches!(
            key,
            KeyCode::Digit1 | KeyCode::Digit2 | KeyCode::KeyR | KeyCode::Enter
        ) {
            #[cfg(any(target_os = "android", test))]
            self.cancel_touches();
            self.game.bus.kind = self.menu.settings.bus;
            self.time = 0.;
            self.suspension = Default::default();
            self.traffic = Default::default();
            self.stories.restart(&self.route, &self.game);
            self.brake = false;
        }
    }
    fn viewpoint(&self) -> View {
        let bus = &self.game.bus;
        let preview = !self.keys.cockpit
            && self.keys.paused
            && self.menu.page == menu::Page::Fleet
            && self.game.travel == 0.;
        let mut look = self.keys.look;
        if preview {
            look = glam::vec2(0.52, -0.28);
        }
        if self.keys.cockpit {
            let eye = self.suspension.camera(bus);
            View {
                eye,
                target: eye + xyz(forward(bus.heading + look.x), (-0.2 - look.y).tan()),
                fov: 64_f32.to_radians(),
            }
        } else {
            let pivot = bus.rear_axle() + bus.rear_forward() * 3.;
            let rear = bus.rear_axle();
            let desired = pivot - forward(bus.rear_heading + look.x) * 15.;
            let reach = self.route.clear_view(rear, desired);
            // Hebe die Kamera beim Ausholen in engen Gassen über das Busdach.
            let eye = xyz(
                rear.lerp(desired, reach),
                7.3 + look.y * 4. + (1. - reach) * 6.,
            );
            View {
                eye,
                target: xyz(
                    pivot.lerp(bus.pos, 0.42)
                        + if preview {
                            forward(bus.rear_heading + look.x).perp() * 7.3
                        } else {
                            glam::Vec2::ZERO
                        },
                    1.25,
                ),
                fov: if preview { 58_f32 } else { 51_f32 }.to_radians(),
            }
        }
    }

    fn draw(&self, gfx: &mut Renderer, output: &wgpu::TextureView) -> wgpu::CommandEncoder {
        let mut objects = std::mem::take(&mut gfx.frame_mesh);
        objects.vertices.clear();
        self.suspension.render(
            &mut objects,
            &self.game.bus,
            vehicle::Appearance {
                line: self.route.service.service_id(),
                door: self.game.door,
                cockpit: self.keys.cockpit,
                brake: self.brake,
                travel: self.game.wheel_travel,
                fine: gfx.effects.models,
            },
        );
        let view = self.viewpoint();
        objects.detail_eye = gfx.effects.models.then_some(view.eye);
        if gfx.effects.particles {
            gfx.particles(&mut objects, view.eye, &self.game.bus, self.time);
        }
        #[cfg(target_os = "android")]
        {
            objects.view = gfx.actor_view(&view);
        }
        self.stories.draw(
            &mut objects,
            &self.route,
            &self.game,
            self.time,
            &self.traffic,
        );
        let zone = self.game.zone(&self.route);
        let marking = (!self.game.finished).then(|| (zone, zone.in_position(&self.game.bus)));
        gfx.scene_time = self.time;
        let mut encoder = gfx.draw(output, view, &objects, marking);
        gfx.frame_mesh = objects;
        gfx.hud.draw(
            &gfx.device,
            &gfx.queue,
            &mut encoder,
            output,
            gfx.size,
            self,
        );
        encoder
    }
}

struct Screen {
    window: Arc<Window>,
    budget: FrameBudget,
    #[cfg(target_os = "android")]
    tablet: render::TabletBudget,
    #[cfg(target_os = "macos")]
    metal: render::MetalBudget,
    applied: Settings,
    instance: wgpu::Instance,
    surface: wgpu::Surface<'static>,
    gfx: Renderer,
    config: wgpu::SurfaceConfiguration,
    #[cfg(not(target_os = "android"))]
    focused: bool,
}
impl Screen {
    #[cfg(target_os = "android")]
    fn frame_budget(_: &Window) -> FrameBudget {
        FrameBudget::new(None)
    }

    #[cfg(not(target_os = "android"))]
    fn frame_budget(window: &Window) -> FrameBudget {
        FrameBudget::new(
            window
                .current_monitor()
                .and_then(|m| m.refresh_rate_millihertz()),
        )
    }

    #[cfg(not(target_os = "android"))]
    fn new(events: &ActiveEventLoop, play: &mut Play, fullscreen: bool) -> Result<Self> {
        let attrs = Window::default_attributes()
            .with_fullscreen(fullscreen.then_some(winit::window::Fullscreen::Borderless(None)))
            .with_title("Öffi Arcade   ·   Wien")
            .with_inner_size(winit::dpi::LogicalSize::new(1280, 720));
        Self::from_window(events.create_window(attrs)?, play)
    }

    fn from_window(window: Window, play: &mut Play) -> Result<Self> {
        let window = Arc::new(window);
        // Vulkan-Erweiterungen müssen beim Erstellen des Geräts feststehen.
        // Die eigentliche Rekonstruktion bleibt bis zur Auswahl ausgeschaltet.
        let instance = Gpu::new(true);
        let surface = instance.instance.create_surface(Arc::clone(&window))?;
        let size = window.inner_size();
        let options = &mut play.menu.settings;
        let mut gfx = Renderer::for_window(
            &instance,
            &surface,
            [size.width.max(1), size.height.max(1)],
            &play.route,
            options.quality,
            options.dlss,
            options.details,
        )?;
        options.quality = Some(gfx.quality);
        if !gfx.dlss_active() && options.scale.factor() < 1. {
            gfx.rescale(options.scale.factor());
        }
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: gfx.format,
            width: size.width,
            height: size.height,
            color_space: wgpu::SurfaceColorSpace::Auto,
            present_mode: wgpu::PresentMode::Fifo,
            // Das zusätzliche Präsentationsbild gleicht kurze CPU-Spitzen am 120-Hz-Display aus.
            desired_maximum_frame_latency: if gfx.quality == Quality::Ultra { 3 } else { 2 },
            alpha_mode: wgpu::CompositeAlphaMode::Auto,
            view_formats: vec![],
        };
        if size.width > 0 && size.height > 0 {
            surface.configure(&gfx.device, &config);
        }
        Ok(Self {
            applied: *options,
            budget: Self::frame_budget(&window),
            #[cfg(target_os = "android")]
            tablet: Default::default(),
            #[cfg(target_os = "macos")]
            metal: Default::default(),
            window,
            instance: instance.instance,
            surface,
            gfx,
            config,
            #[cfg(not(target_os = "android"))]
            focused: true,
        })
    }

    fn observe(&mut self, play: &mut Play, elapsed: f32) {
        play.menu.observe(elapsed);
        #[cfg(target_os = "android")]
        if self.gfx.quality == Quality::Tablet {
            if !play.keys.paused && !play.game.finished {
                let distance = self.tablet.observe(elapsed);
                self.gfx.detail_radius = self.tablet.detail_radius;
                if play.menu.settings.details.distance.is_none() {
                    self.gfx.set_view_distance(distance);
                }
            }
            return;
        }
        #[cfg(target_os = "macos")]
        if self.gfx.quality == Quality::Ultra {
            if !play.keys.paused
                && !play.game.finished
                && let Some(level) = self.metal.ultra(elapsed)
            {
                let s = play.menu.settings;
                self.gfx.adapt_ultra(s.details, s.scale.factor(), level);
                println!("Ultra · Stufe {level} · {:?}", self.gfx.internal_size());
            }
            return;
        }
        if !play.keys.paused
            && !play.game.finished
            && play.menu.settings.scale == Scale::Auto
            && !self.gfx.dlss_active()
        {
            #[cfg(target_os = "macos")]
            if self.gfx.quality == Quality::Hoch {
                if let Some(level) = self.metal.observe(elapsed) {
                    self.gfx.set_rays(level == 0);
                    let scale = [1., 1., 0.75, 0.7, 0.5][level as usize];
                    self.gfx.scale_world(
                        scale,
                        level == 2 && play.menu.settings.details.msaa.is_none(),
                    );
                    println!(
                        "Metal Auto · Stufe {level} · {:?} · RT {} · MetalFX {}",
                        self.gfx.internal_size(),
                        self.gfx.tracing(),
                        self.gfx.temporal_active()
                    );
                }
            } else if let Some(scale) = self.budget.observe(elapsed) {
                self.gfx.rescale(scale);
            }
            #[cfg(not(target_os = "macos"))]
            if let Some(scale) = self.budget.observe(elapsed) {
                self.gfx.rescale(scale);
            }
        }
    }

    fn render(&mut self, play: &mut Play, persist: bool) -> Result<bool> {
        let size = self.window.inner_size();
        if size.width == 0 || size.height == 0 {
            return Ok(false);
        }
        let resized = size.width != self.config.width || size.height != self.config.height;
        if resized {
            self.config.width = size.width;
            self.config.height = size.height;
            self.gfx.resize(size.into());
            self.surface.configure(&self.gfx.device, &self.config);
        }
        let menu = &mut play.menu;
        let next = menu.settings;
        let reconfigure = next.quality != self.applied.quality || next.dlss != self.applied.dlss;
        #[cfg(not(target_os = "android"))]
        if reconfigure
            && (next.quality == Some(Quality::Ultra)
                || self.applied.quality == Some(Quality::Ultra))
        {
            self.config.desired_maximum_frame_latency = if next.quality == Some(Quality::Ultra) {
                3
            } else {
                2
            };
            self.surface.configure(&self.gfx.device, &self.config);
        }
        if std::mem::take(&mut play.route_changed) {
            self.gfx.replace_city(&play.route);
            menu.reset_meter();
            #[cfg(target_os = "android")]
            {
                self.tablet = Default::default();
            }
        }
        if reconfigure || next.details != self.applied.details {
            #[cfg(target_os = "android")]
            {
                self.tablet = Default::default();
            }
            menu.reset_meter();
            self.gfx
                .apply_graphics(&play.route, menu.quality(), next.dlss, next.details);
        }
        if resized
            || reconfigure
            || next.scale != self.applied.scale
            || (cfg!(target_os = "macos") && next.details != self.applied.details)
        {
            #[cfg(target_os = "macos")]
            {
                self.metal = Default::default();
                self.gfx.set_rays(true);
            }
            self.budget = Self::frame_budget(&self.window);
            menu.reset_meter();
            if !self.gfx.dlss_active() {
                #[cfg(target_os = "macos")]
                if self.gfx.quality == Quality::Ultra {
                    self.gfx.adapt_ultra(next.details, next.scale.factor(), 0);
                }
                self.gfx.rescale(next.scale.factor());
            }
        }
        if next != self.applied {
            self.applied = next;
            if persist {
                menu.save_failed = next.save().inspect_err(|e| eprintln!("{e:#}")).is_err();
            }
        }
        menu.read_renderer(&self.gfx);
        let frame = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame)
            | wgpu::CurrentSurfaceTexture::Suboptimal(frame) => frame,
            wgpu::CurrentSurfaceTexture::Lost => {
                self.surface = self.instance.create_surface(Arc::clone(&self.window))?;
                self.surface.configure(&self.gfx.device, &self.config);
                return Ok(false);
            }
            wgpu::CurrentSurfaceTexture::Outdated => {
                self.surface.configure(&self.gfx.device, &self.config);
                return Ok(false);
            }
            wgpu::CurrentSurfaceTexture::Timeout | wgpu::CurrentSurfaceTexture::Occluded => {
                return Ok(false);
            }
            wgpu::CurrentSurfaceTexture::Validation => anyhow::bail!("Ungültige Fensterausgabe"),
        };
        #[cfg(target_os = "macos")]
        let start = Instant::now();
        let encoder = play.draw(
            &mut self.gfx,
            &frame.texture.create_view(&Default::default()),
        );
        self.gfx.queue.submit([encoder.finish()]);
        #[cfg(target_os = "macos")]
        if self.metal.sample_due() && !play.keys.paused && !play.game.finished {
            self.gfx.device.poll(wgpu::PollType::wait_indefinitely())?;
            self.metal.sample(start.elapsed().as_secs_f32());
        }
        #[cfg(not(target_os = "android"))]
        self.window.pre_present_notify();
        self.gfx.queue.present(frame);
        Ok(true)
    }
}

#[cfg(not(target_os = "android"))]
struct App {
    play: Play,
    screen: Option<Screen>,
    pad: Option<Pad>,
    sound: Option<oeffi_arcade::sound::Sound>,
    last: Instant,
    dragging: bool,
    cursor: Option<Vec2>,
    smoke: Option<usize>,
    drive: Option<measurement::Drive>,
    fullscreen: bool,
    error: Option<anyhow::Error>,
}
#[cfg(not(target_os = "android"))]
impl App {
    fn redraw(&mut self, events: &ActiveEventLoop) -> Result<()> {
        let Some(screen) = &mut self.screen else {
            return Ok(());
        };
        let now = Instant::now();
        let elapsed = (now - self.last).as_secs_f32();
        let dt = elapsed.min(0.08);
        self.last = now;
        if let Some(frame) = &mut self.smoke {
            match *frame {
                0 => {
                    self.play.key(KeyCode::Digit1);
                    self.play.keys.held.insert(KeyCode::KeyW);
                }
                8 => self.play.key(KeyCode::KeyC),
                12 => {
                    self.play.key(KeyCode::KeyP);
                    self.play.key(KeyCode::Tab);
                    self.play.key(KeyCode::ArrowRight);
                }
                13 => {
                    ensure!(
                        self.play.keys.paused && screen.gfx.quality == self.play.menu.quality(),
                        "Grafikprofil nicht übernommen"
                    );
                    self.play.key(KeyCode::ArrowDown);
                    self.play.key(KeyCode::ArrowLeft);
                }
                14 => {
                    let base = screen.gfx.quality.internal(screen.gfx.size);
                    ensure!(
                        screen.gfx.internal_size()[0] < base[0],
                        "Skalierung nicht übernommen"
                    );
                    self.play.key(KeyCode::KeyP);
                    self.play.key(KeyCode::F3);
                }
                15 => {
                    ensure!(
                        !self.play.keys.paused
                            && screen.gfx.quality == self.play.menu.quality()
                            && self.play.game.travel > 0.,
                        "Schnellwechsel fehlgeschlagen"
                    );
                    println!("Profilwechsel ohne Neustart");
                }
                16 => {
                    if screen.gfx.dlss_available() {
                        for key in [
                            KeyCode::KeyP,
                            KeyCode::Tab,
                            KeyCode::ArrowDown,
                            KeyCode::ArrowDown,
                            KeyCode::Enter,
                        ] {
                            self.play.key(key);
                        }
                    } else {
                        println!("DLSS nicht verfügbar");
                    }
                }
                17 if self.play.keys.paused => {
                    ensure!(screen.gfx.dlss_active(), "DLSS ist im Menü nicht aktiv");
                    self.play.key(KeyCode::Enter);
                }
                18 if self.play.keys.paused => {
                    ensure!(!screen.gfx.dlss_active(), "DLSS ist noch aktiv");
                    self.play.key(KeyCode::Escape);
                    println!("DLSS live umgeschaltet");
                }
                19 => {
                    use KeyCode::*;
                    for key in [
                        KeyP, Tab, Tab, ArrowRight, ArrowDown, ArrowLeft, ArrowDown, ArrowRight,
                        ArrowDown, ArrowRight,
                    ] {
                        self.play.key(key);
                    }
                }
                20 => {
                    let fx = screen.applied.details.resolve(screen.gfx.quality);
                    ensure!(
                        (fx.shadow, fx.mirror, fx.samples, fx.distance) == (0, 1, 1, 80),
                        "Grafikdetails nicht übernommen"
                    );
                    if screen.gfx.quality == Quality::Ultra {
                        for _ in 0..3 {
                            self.play.key(KeyCode::ArrowDown);
                        }
                    }
                    self.play.key(KeyCode::ArrowDown);
                    self.play.key(KeyCode::Enter);
                }
                21 => {
                    ensure!(
                        screen.applied.details == Default::default(),
                        "Profilwerte nicht wiederhergestellt"
                    );
                    self.play.key(KeyCode::Escape);
                    println!("Grafikdetails live geändert");
                }
                30 => {
                    ensure!(
                        self.play.game.travel > 1. && self.play.keys.cockpit,
                        "Keine Bewegung im Cockpit ({} m, Cockpit {})",
                        self.play.game.travel,
                        self.play.keys.cockpit
                    );
                    self.play.keys.held.clear();
                    self.play.key(KeyCode::KeyR);
                }
                34 => {
                    ensure!(self.play.game.travel == 0., "Neustart fehlgeschlagen");
                    println!("Probefahrt beendet");
                    events.exit();
                    return Ok(());
                }
                _ => {}
            }
            *frame += 1;
            self.play.tick(0.05);
        } else if screen.focused || self.drive.is_some() {
            screen.observe(&mut self.play, elapsed);
            if let Some(drive) = &mut self.drive {
                drive.check_output(now)?;
                drive.advance(&mut self.play, dt);
            } else {
                self.play.frame(self.pad.as_mut(), dt);
            }
        }
        if self.play.menu.quit {
            events.exit();
            return Ok(());
        }
        if let Some(sound) = &mut self.sound {
            let k = &self.play.keys;
            sound.update(
                &self.play.game,
                self.play.throttle,
                k.horn || k.held.contains(&KeyCode::KeyH),
                !screen.focused
                    || k.paused
                    || k.silent
                    || self.smoke.is_some()
                    || self.drive.is_some(),
            );
        }
        if screen.render(&mut self.play, self.smoke.is_none() && self.drive.is_none())?
            && let Some(drive) = &mut self.drive
            && drive.presented(&screen.gfx, &self.play)
        {
            events.exit();
            return Ok(());
        }
        if screen.focused || self.smoke.is_some() || self.drive.is_some() {
            screen.window.request_redraw();
        }
        Ok(())
    }
}

#[cfg(not(target_os = "android"))]
impl ApplicationHandler for App {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.screen.is_some() {
            return;
        }
        match Screen::new(events, &mut self.play, self.fullscreen) {
            Ok(screen) => {
                self.last = Instant::now();
                screen.window.request_redraw();
                self.screen = Some(screen);
            }
            Err(e) => {
                self.error = Some(e);
                events.exit();
            }
        }
    }
    fn suspended(&mut self, _: &ActiveEventLoop) {
        self.screen = None;
    }
    fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => events.exit(),
            // Systemereignisse dürfen die simulierten Tasten nicht freigeben.
            _ if self.smoke.is_some() && !matches!(event, WindowEvent::RedrawRequested) => {}
            WindowEvent::Focused(f) => {
                if !f {
                    self.play.keys.held.clear();
                    self.play.cancel_pointer();
                    self.cursor = None;
                    self.dragging = false;
                    self.play.keys.look = Vec2::ZERO;
                } else if let Some(pad) = &mut self.pad {
                    pad.restore_focus(&mut self.play.keys);
                }
                if let Some(screen) = &mut self.screen {
                    screen.focused = f;
                    screen.window.request_redraw();
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if let PhysicalKey::Code(key) = event.physical_key {
                    self.play.keys.pad = false;
                    if event.state.is_pressed() {
                        if !event.repeat {
                            self.play.menu.hover = None;
                            self.play.key(key);
                        }
                        if !self.play.keys.paused {
                            self.play.keys.held.insert(key);
                        }
                    } else {
                        self.play.keys.held.remove(&key);
                    }
                }
            }
            WindowEvent::MouseInput {
                button: button @ (MouseButton::Left | MouseButton::Right),
                state,
                ..
            } => {
                let mut used = false;
                if button == MouseButton::Left
                    && let (Some(screen), Some(position)) = (&self.screen, self.cursor)
                {
                    used = self
                        .play
                        .pointer(screen.gfx.size, None, position, state.is_pressed());
                }
                if self.dragging && !state.is_pressed() {
                    self.play.keys.look = Vec2::ZERO;
                }
                self.dragging = state.is_pressed() && !used && !self.play.keys.paused;
            }
            WindowEvent::Touch(t) => {
                use winit::event::TouchPhase;
                if t.phase == TouchPhase::Cancelled {
                    self.play.cancel_pointer();
                } else if t.phase != TouchPhase::Moved
                    && let Some(screen) = &self.screen
                {
                    let pos = Vec2::new(t.location.x as f32, t.location.y as f32);
                    self.play.pointer(
                        screen.gfx.size,
                        Some(t.id),
                        pos,
                        t.phase == TouchPhase::Started,
                    );
                }
            }
            WindowEvent::CursorLeft { .. } => {
                self.cursor = None;
                self.play.cancel_pointer();
                self.dragging = false;
            }
            WindowEvent::CursorMoved { position, .. } => {
                let p = Vec2::new(position.x as f32, position.y as f32);
                if let Some(prev) = self.cursor.replace(p)
                    && self.dragging
                    && !self.play.keys.paused
                {
                    self.play.keys.turn((p - prev) * 0.004);
                } else if let Some(screen) = &self.screen {
                    self.play.menu.hover = hud::hit(&self.play, screen.gfx.size, p);
                }
            }
            WindowEvent::RedrawRequested => {
                if let Err(e) = self.redraw(events) {
                    self.error = Some(e);
                    events.exit();
                }
            }
            _ => {}
        }
    }
}

fn validate_assets() -> Result<()> {
    oeffi_arcade::assets::validate()?;
    oeffi_arcade::street::validate()?;
    oeffi_arcade::life::validate()?;
    vehicle::validate()?;
    oeffi_arcade::mesh::validate()?;
    Ok(())
}

impl Play {
    fn start_session(&mut self) {
        // Nur interaktive Fahrten variieren. Referenzfahrten und Aufnahmen
        // verwenden unabhängig von Hardware und Grafikprofil immer Fahrt 0.
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos() as u64;
        self.stories = Stories::new(&self.route, &self.game, seed);
        self.menu.settings = Settings::load();
        self.game.bus.kind = self.menu.settings.bus;
        #[cfg(not(target_os = "macos"))]
        if self.menu.settings.quality == Some(Quality::Ultra) {
            self.menu.settings.quality = Some(Quality::Hoch);
        }
    }
}

#[cfg(not(target_os = "android"))]
fn main() -> Result<()> {
    validate_assets()?;
    let mut args: Vec<_> = std::env::args().skip(1).collect();
    let mut quality = None;
    let available = cfg!(all(
        feature = "dlss",
        target_os = "linux",
        target_arch = "x86_64"
    ));
    let mut bus = None;
    let mut dlss = false;
    for a in &args {
        match a.as_str() {
            "--grafik=tablet" => quality = Some(Quality::Tablet),
            "--grafik=mittel" => quality = Some(Quality::Mittel),
            #[cfg(target_os = "macos")]
            "--grafik=ultra" => quality = Some(Quality::Ultra),
            "--grafik=hoch" => quality = Some(Quality::Hoch),
            "--bus=solo" => bus = Some(oeffi_arcade::drive::BusType::Solo),
            "--bus=gelenk" => bus = Some(oeffi_arcade::drive::BusType::Articulated),
            s if s.starts_with("--bus=") => anyhow::bail!("Bus unbekannt. Wähle solo oder gelenk."),
            "--dlss" => dlss = true,
            s if let Some(path) = s.strip_prefix("--architektur=") => {
                architecture::load(std::path::Path::new(path))?;
            }
            s if s.starts_with("--grafik=") => {
                anyhow::bail!(
                    "Grafikprofil unbekannt. Verfügbar sind {:?}",
                    menu::PROFILES
                )
            }
            _ => {}
        }
    }
    let selected = args.iter().find_map(|arg| match arg.as_str() {
        "--98a" => Some(menu::Line::Essling),
        "--88b" => Some(menu::Line::Wegmayersiedlung),
        "--88b-r" => Some(menu::Line::Seestadt),
        _ => None,
    });
    let full = |practice, auto| {
        if let Some(line) = selected {
            Play::on_route(line.load().expect("Strecke"), practice, auto)
        } else {
            Play::line(practice, auto)
        }
    };
    architecture::validate()?;
    args.retain(|a| {
        a != "--98a"
            && a != "--88b"
            && a != "--88b-r"
            && !a.starts_with("--bus=")
            && !a.starts_with("--grafik=")
            && !a.starts_with("--architektur=")
            && a != "--dlss"
    });
    if dlss && !available {
        eprintln!("Dieser Build enthält kein DLSS. Starte mit dem Standardrenderer.");
    }
    let dlss = dlss && available && !matches!(quality, Some(Quality::Tablet | Quality::Mittel));
    if let [flag, mode, path] = args.as_slice()
        && flag == "--capture"
    {
        let mut play = if let Some(number) = mode.strip_prefix("station-") {
            let mut play = full(false, true);
            let stop = number.parse::<usize>()?;
            ensure!(
                (1..=play.route.at.len()).contains(&stop),
                "Unbekannte Haltestelle"
            );
            let index = stop - 1;
            let (pos, f) = play.route.frame(play.route.at[index]);
            play.game.bus = oeffi_arcade::drive::Bus::new(pos, f.x.atan2(-f.y));
            play.game.done[..index].fill(true);
            play.game.next = index;
            play
        } else {
            if mode == "bus" || selected.is_some() {
                full(mode == "kurve", true)
            } else {
                Play::new(mode == "kurve", true)
            }
        };
        play.keys.cockpit = matches!(mode.as_str(), "cockpit" | "halt-cockpit");
        if matches!(mode.as_str(), "halt" | "halt-cockpit") {
            play.game.step(&play.route, 5., Default::default(), &[]);
            let (pos, f) = play.route.frame(play.route.at[1] - 23.);
            play.game.bus = oeffi_arcade::drive::Bus::new(pos, f.x.atan2(-f.y));
            play.game.bus.speed = 6.;
            play.keys.pad = true;
        }
        if let Some(kind) = bus {
            play.activate(menu::Action::SetBus(kind));
        }
        let preview = matches!(
            mode.as_str(),
            "optionen" | "details" | "bus" | "steuerung" | "optionen-pad"
        );
        let mut gfx = Renderer::for_route(
            &Gpu::new(dlss || preview),
            None,
            [1280, 720],
            &play.route,
            quality,
        )?;
        if preview {
            gfx.apply_graphics(&play.route, gfx.quality, dlss, play.menu.settings.details);
            play.menu.settings.quality = Some(gfx.quality);
            play.menu.settings.dlss = gfx.dlss_active();
            play.menu.read_renderer(&gfx);
            play.key(KeyCode::KeyP);
            play.keys.pad = mode == "optionen-pad";
            play.activate(menu::Action::Show(match mode.as_str() {
                "bus" => menu::Page::Fleet,
                "details" => menu::Page::Details,
                "steuerung" => menu::Page::Help,
                _ => menu::Page::Graphics,
            }));
        }
        if gfx.dlss_active() {
            let image = gfx.canvas();
            for _ in 0..12 {
                let encoder = play.draw(&mut gfx, &image.create_view(&Default::default()));
                gfx.queue.submit([encoder.finish()]);
            }
        }
        let image = gfx.canvas();
        let encoder = play.draw(&mut gfx, &image.create_view(&Default::default()));
        return gfx.save(encoder, &image, path);
    }
    let smoke = args.iter().any(|a| a == "--smoke").then_some(0);
    let short = args.iter().any(|a| a == "--kurz");
    let start = |practice, auto| {
        if short {
            Play::new(practice, auto)
        } else {
            full(practice, auto)
        }
    };
    let mut play = start(
        args.iter().any(|a| a == "--kurve"),
        !args.iter().any(|a| a == "--manuell"),
    );
    let drive = args
        .iter()
        .any(|a| a == "--messfahrt")
        .then(measurement::Drive::default);
    if drive.is_some() {
        play.keys.cockpit = args.iter().any(|a| a == "--kamera=cockpit");
    }
    if smoke.is_none() && drive.is_none() {
        play.start_session();
    }
    if let Some(kind) = bus {
        play.activate(menu::Action::SetBus(kind));
    }
    let settings = &mut play.menu.settings;
    if quality.is_some() || dlss {
        settings.quality = quality.or(Some(Quality::Hoch));
        settings.dlss = dlss;
        settings.scale = Scale::Auto;
    }
    settings.dlss &= available && settings.quality == Some(Quality::Hoch);
    let sdl = sdl3::init()?;
    let pad = Pad::open(&sdl)
        .map_err(|e| eprintln!("Controller nicht verfügbar: {e}"))
        .ok();
    let ultra = settings.quality == Some(Quality::Ultra);
    let mut app = App {
        screen: None,
        play,
        pad,
        sound: oeffi_arcade::sound::Sound::open(&sdl)
            .map_err(|e| eprintln!("Ton nicht verfügbar: {e}"))
            .ok(),
        last: Instant::now(),
        dragging: false,
        cursor: None,
        fullscreen: drive.is_some()
            || (cfg!(target_os = "macos")
                && smoke.is_none()
                && !args.iter().any(|a| a == "--fenster")
                && (ultra
                    || std::env::current_exe().is_ok_and(|path| {
                        path.parent().is_some_and(|p| p.ends_with("Contents/MacOS"))
                    }))),
        smoke,
        drive,
        error: None,
    };
    EventLoop::new()?.run_app(&mut app)?;
    if let Some(err) = app.error {
        return Err(err);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn holding_the_brake_recovers_an_overshoot_and_releasing_it_triggers_boarding() {
        let mut p = Play::new(false, true);
        p.tick(5.);
        let (pos, f) = p.route.frame(p.route.at[1] + 9.);
        p.game.bus = oeffi_arcade::drive::Bus::new(pos, f.x.atan2(-f.y));
        p.game.bus.speed = 10.;
        p.keys.held.insert(KeyCode::KeyS);
        let mut was_past = false;
        let mut reversed = false;
        for _ in 0..600 {
            p.frame(None, 1. / 60.);
            let zone = p.game.zone(&p.route);
            was_past |= zone.along(p.game.bus.pos) > 15.;
            reversed |= p.keys.reversing() && p.game.bus.speed < -1.;
            if reversed && zone.in_position(&p.game.bus) {
                p.keys.held.clear();
                break;
            }
        }
        assert!(was_past && reversed && p.keys.held.is_empty());
        for _ in 0..300 {
            p.frame(None, 1. / 60.);
        }
        assert!(p.game.done[1] && p.game.halt_points > 0);
        assert_eq!(p.game.bus.speed, 0.);
        assert!(!p.keys.reversing());
    }

    #[test]
    fn street_scenes_are_repeatable_until_a_new_trip_starts() {
        fn scene(p: &Play) -> Vec<u8> {
            let mut mesh = oeffi_arcade::mesh::Mesh::default();
            p.stories
                .draw(&mut mesh, &p.route, &p.game, p.time, &p.traffic);
            bytemuck::cast_slice(&mesh.vertices).to_vec()
        }
        let mut p = Play::line(false, true);
        let first = scene(&p);
        assert!(first == scene(&Play::line(false, true)));
        p.tick(0.1);
        let before = scene(&p);
        p.key(KeyCode::KeyC);
        p.key(KeyCode::KeyP);
        p.tick(2.);
        assert!(before == scene(&p));
        p.key(KeyCode::KeyP);
        p.key(KeyCode::KeyR);
        assert_eq!(p.time, 0.);
        assert!(first != scene(&p));
    }

    #[test]
    fn restart_rewinds_traffic_but_keeps_preferences() {
        let mut p = Play::new(false, false);
        p.tick(0.06);
        p.key(KeyCode::KeyR);
        assert_eq!(p.time, 0.);
        assert!(!p.game.auto);
    }
    #[test]
    fn pause_stops_traffic_and_pedals() {
        let mut p = Play::new(true, true);
        p.keys.held.insert(KeyCode::KeyW);
        p.key(KeyCode::KeyP);
        p.tick(0.05);
        assert_eq!(p.time, 0.);
        assert_eq!(p.game.bus.speed, 0.);
    }
}

#[cfg(any(test, all(target_os = "android", feature = "android-messfahrt")))]
mod android_drive;

#[cfg(any(not(target_os = "android"), feature = "android-messfahrt"))]
#[path = "../tests/support/mod.rs"]
mod support;

#[cfg(test)]
mod sightlines {
    use super::*;
    use glam::Vec3Swizzles;
    #[test]
    fn donaustadt_serves_all_stops() {
        for (line, practice) in [
            (menu::Line::Essling, false),
            (menu::Line::Wegmayersiedlung, false),
            (menu::Line::Wegmayersiedlung, true),
            (menu::Line::Seestadt, false),
            (menu::Line::Seestadt, true),
        ] {
            for kind in menu::BUSES {
                let mut p = Play::on_route(line.load().unwrap(), practice, true);
                p.activate(menu::Action::SetBus(kind));
                for _ in 0..120000 {
                    p.step(support::input_for(&p.game, &p.route), 1. / 60.);
                    if p.game.finished {
                        break;
                    }
                }
                assert!(
                    p.game.finished
                        && p.game.done[..=p.game.terminus(&p.route)]
                            .iter()
                            .all(|served| *served),
                    "{line:?} {practice} {kind:?} {:?} {:?} {}",
                    p.game.done,
                    p.route.project(p.game.bus.pos),
                    p.game.notice
                );
            }
        }
    }

    #[test]
    fn solo_completes_the_full_line_without_a_trailer() {
        let mut p = Play::line(false, true);
        p.activate(menu::Action::SetBus(oeffi_arcade::drive::BusType::Solo));
        for _ in 0..90000 {
            p.step(support::input_for(&p.game, &p.route), 1. / 60.);
            assert_eq!(p.game.bus.kind, oeffi_arcade::drive::BusType::Solo);
            assert_eq!(p.game.bus.rear_heading, p.game.bus.heading);
            if p.game.finished {
                break;
            }
        }
        assert!(
            p.game.finished && p.game.done.iter().all(|served| *served),
            "{:?}",
            p.game.done
        );
    }

    #[test]
    fn chase_view_never_disappears_behind_a_wall_on_the_reference_drive() {
        let mut p = Play::new(false, true);
        let mut walls = vec![];
        for h in &p.route.buildings {
            if h.height < 3. {
                continue;
            }
            for (&a, &b) in h.base.iter().zip(h.base.iter().cycle().skip(1)) {
                walls.push([a, b]);
            }
        }
        let mut blocked = Vec::new();
        for i in 0..12000 {
            let command = support::input_for(&p.game, &p.route);
            let dt = 1. / 60.;
            p.traffic.step(&p.route, &p.game.bus, dt);
            p.game
                .step(&p.route, dt, command, &p.traffic.obstacles(&p.route));
            p.time += dt;
            let (s, _) = p.route.project(p.game.bus.pos);
            if p.game.finished {
                break;
            }
            if i % 10 != 0 {
                continue;
            }
            let yaw = if i % 20 == 0 { 0.0 } else { 1.1 };
            p.keys.look.x = yaw;
            let origin = p.viewpoint().eye.xz();
            p.keys.look.x = 0.;
            let ray = p.game.bus.rear_axle() - origin;
            for &[a, b] in &walls {
                let edge = b - a;
                let denom = ray.perp_dot(edge);
                let along = (a - origin).perp_dot(edge) / denom;
                let cross = (a - origin).perp_dot(ray) / denom;
                if (0.0..1.).contains(&along) && (0.0..1.).contains(&cross) {
                    blocked.push(s);
                    break;
                }
            }
        }
        assert!(p.game.finished);
        assert!(
            blocked.is_empty(),
            "Sicht blockiert in {} Kameraproben",
            blocked.len()
        );
    }
}

#[test]
fn normal_start_and_controller_shortcuts_use_the_whole_line() {
    let mut play = Play::line(false, true);
    assert_eq!(play.route.names[play.game.next], "Alser Straße, Skodagasse");
    play.key(KeyCode::Digit1);
    assert_eq!(play.route.names[play.game.next], "Haus des Meeres");
    play.key(KeyCode::Digit2);
    assert_eq!(play.game.terminus(&play.route), 17);
    assert_eq!(play.game.next, 0);
}
