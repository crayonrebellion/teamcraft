//! Connects the game, the interface, the pictures, and the sounds. It has no window, so a test can use it.

use crate::model::Model;
use crate::screen::{Interface, Screen};
use crate::session::{Panel, Session};
use crate::settings::{self, Key};
use crate::ui::{self, Panels, Pictures, menu::Menu};
use crate::update::Updates;
use egui::{Context, PlatformOutput, RawInput, Rect, Vec2};
use glam::DVec3;
use teamcraft_audio::AudioPlayer;
use teamcraft_rules::BlockHit;
use teamcraft_net::ClientState;
use teamcraft_render::{Camera, Daylight, Picture, Shape};
use std::time::Instant;
use wgpu::TextureView;
use winit::keyboard::{Key as NamedKey, KeyCode};

/// The parts of the time of one picture in milliseconds, and the facts about the graphics device.
#[derive(Default)]
pub struct Speed { pub work: f64, pub wait: f64, pub graphics: f64, pub device: String }

impl Speed {
    /// Adds the times of one picture to the mean times.
    pub fn add(&mut self, work: f64, wait: f64) {
        self.work += (work - self.work) * 0.05;
        self.wait += (wait - self.wait) * 0.05;
    }

    fn lines(&self, (width, height): (u32, u32)) -> Vec<String> {
        if self.device.is_empty() { return vec![]; }
        vec![format!("Game {:.1} ms, graphics card {:.1} ms, wait for the screen {:.1} ms", self.work, self.graphics, self.wait), format!("{}, {width} x {height}", self.device)]
    }
}

pub struct Game {
    pub model: Model,
    pub ctx: Context,
    pub audio: Option<AudioPlayer>,
    pub menu: Menu,
    pub panels: Panels,
    pub updates: Updates,
    /// The size of the window in pixels, and the number of pixels in one point.
    pub size: (u32, u32),
    pub points: f32,
    /// The mean time of the last pictures in seconds, and the longest time.
    pub frame_time: f64,
    pub longest_time: f64,
    pub speed: Speed,
    pictures: Pictures,
    start: Instant,
    last_picture: f64,
    /// The last call of the function `update`.
    pub last_update: f64,
    /// The self-test closes the game with this value.
    pub wants_exit: bool,
}

/// The things that one picture shows.
struct Scene { camera: Camera, daylight: Daylight, hit: Option<BlockHit>, shapes: Vec<Shape>, overlays: Vec<Shape> }

impl Game {
    pub fn new(has_sound: bool) -> Self {
        let ctx = Context::default();
        ui::prepare(&ctx);
        ctx.options_mut(|o| o.zoom_with_keyboard = false);
        let audio = has_sound.then(|| settings::read(|s| AudioPlayer::new(s.sound_volume as f32, s.music_volume as f32)));
        let mut model = Model::default();
        model.load_worlds();
        Self {
            model, ctx, audio, menu: Menu::default(), panels: Panels::default(), updates: Updates::default(), size: (1280, 760), points: 1.0, frame_time: 0.0, longest_time: 0.0, speed: Speed::default(),
            pictures: Pictures::default(), start: Instant::now(), last_picture: 0.0, last_update: 0.0, wants_exit: false,
        }
    }

    /// The time in seconds. It does not start at zero, because zero means "never" in some parts of the game.
    pub fn now(&self) -> f64 { self.start.elapsed().as_secs_f64() + 10.0 }

    pub fn session(&mut self) -> Option<&mut Session> { self.model.session.as_mut() }

    /// Does the mouse turn the view?
    pub fn is_controlling(&self) -> bool { self.model.session.as_ref().is_some_and(|s| s.is_controlling() && s.ready_part >= 0.6) }

    /// Continues the game without a picture.
    pub fn update(&mut self, screen: &mut Screen) -> Option<(Camera, Option<BlockHit>)> {
        let now = self.now();
        self.last_update = now;
        let ended = match self.model.session.as_ref().map(|s| &s.client.state) { Some(ClientState::Ended(reason)) => Some(reason.clone()), _ => None };
        if let Some(reason) = ended { self.model.leave(Some(reason)); }
        self.model.update();
        let aspect = self.size.0 as f32 / self.size.1.max(1) as f32;
        let result = self.model.session.as_mut().map(|session| session.advance(now, aspect));
        if let Some(audio) = &mut self.audio { (audio.sound_volume, audio.music_volume) = settings::read(|s| (s.sound_volume as f32, s.music_volume as f32)); }
        match &mut self.model.session {
            Some(session) => {
                screen.renderer.view_distance = session.view_distance();
                screen.renderer.request_style(settings::read(|s| s.style()));
                for (position, mesh) in session.meshes.drain(..) { match mesh { Some(mesh) => screen.renderer.set_mesh(mesh, position), None => screen.renderer.remove_mesh(position) } }
                let right = DVec3::new(session.yaw.cos() as f64, 0.0, session.yaw.sin() as f64);
                let played = std::mem::take(&mut session.played);
                if let Some(audio) = &mut self.audio {
                    for sound in played { audio.play(sound.sound, sound.volume, sound.pitch, sound.offset, right, now); }
                    audio.update(session.tune, session.rain, now);
                }
            }
            None => {
                if screen.renderer.column_count() > 0 { screen.renderer.remove_all(); }
                if let Some(audio) = &mut self.audio { audio.update(None, 0.0, now); }
            }
        }
        result
    }

    fn scene(&mut self, screen: &mut Screen, time: f64) -> Option<Scene> {
        let (camera, hit) = self.update(screen)?;
        let session = self.model.session.as_mut()?;
        let shapes = session.figures(time);
        Some(Scene { daylight: session.daylight(&camera), overlays: session.overlays(&camera), hit: hit.filter(|_| session.panel == Panel::None), camera, shapes })
    }

    fn interface(&mut self, input: RawInput) -> (Interface, PlatformOutput) {
        let ctx = self.ctx.clone();
        // The interface becomes larger with the window.
        let window = Vec2::new(self.size.0 as f32, self.size.1 as f32) / self.points;
        ctx.set_zoom_factor((window.x / 1180.0).min(window.y / 720.0).clamp(0.6, 1.5));
        let mut leaves = false;
        self.panels.speed = if self.model.session.as_ref().is_some_and(|s| s.panel == Panel::Pause) { self.speed.lines(self.size) } else { vec![] };
        let output = ctx.run_pass(input, |ctx| match &mut self.model.session {
            Some(session) => leaves |= ui::game(ctx, session, &mut self.panels, &mut self.pictures),
            None => self.menu.show(ctx, &mut self.model, &self.updates),
        });
        if leaves {
            self.panels = Panels::default();
            self.model.leave(None);
        }
        let points = output.pixels_per_point;
        (Interface { shapes: ctx.tessellate(output.shapes, points), textures: output.textures_delta, points }, output.platform_output)
    }

    fn count(&mut self) -> f64 {
        let now = self.now();
        let time = now - self.last_picture;
        self.last_picture = now;
        if time < 1.0 {
            self.frame_time += (time - self.frame_time) * 0.02;
            self.longest_time = self.longest_time.max(time);
        }
        if let Some(session) = &mut self.model.session { session.count_frame(); }
        time
    }

    fn picture<'a>(&self, scene: &'a Scene) -> Option<Picture<'a>> {
        let session = self.model.session.as_ref()?;
        Some(Picture {
            seconds: session.now as f32, is_underwater: session.is_underwater(&scene.camera), shapes: &scene.shapes, overlays: &scene.overlays,
            selected: scene.hit.as_ref().map(|h| h.position), progress: session.dig_progress, ..Picture::new(scene.camera, scene.daylight)
        })
    }

    /// Makes one picture in the window.
    pub fn frame(&mut self, input: RawInput, screen: &mut Screen, view: &TextureView) -> PlatformOutput {
        let time = self.count();
        let scene = self.scene(screen, time);
        let (interface, output) = self.interface(input);
        let picture = scene.as_ref().and_then(|s| self.picture(s));
        screen.draw(picture.as_ref(), interface, view, self.size);
        output
    }

    /// Makes one picture for a file. It has the same content as the window.
    pub fn capture(&mut self, input: RawInput, screen: &mut Screen) -> Result<image::RgbaImage, String> {
        let time = self.count();
        let scene = self.scene(screen, time);
        let (interface, _) = self.interface(input);
        let picture = scene.as_ref().and_then(|s| self.picture(s));
        screen.capture(picture.as_ref(), interface, self.size)
    }

    /// The input of a window without events.
    pub fn empty_input(&self) -> RawInput {
        let mut input = RawInput { time: Some(self.now()), focused: true, ..Default::default() };
        let points = self.points * self.ctx.zoom_factor();
        input.screen_rect = Some(Rect::from_min_size(Default::default(), Vec2::new(self.size.0 as f32, self.size.1 as f32) / points));
        input.viewports.entry(input.viewport_id).or_default().native_pixels_per_point = Some(self.points);
        input
    }

    /// Handles a key. Returns true when the interface must not get the key.
    pub fn key(&mut self, code: KeyCode, meaning: &NamedKey, is_pressed: bool, is_repeat: bool) -> bool {
        let waiting = if self.model.session.is_some() { &mut self.panels.options.waiting } else { &mut self.menu.options.waiting };
        if let Some(action) = *waiting {
            // The settings panel waits for a new key.
            if !is_pressed { return true; }
            if let Some(key) = Key::new(code, meaning) { Session::set_key(key, action); }
            *waiting = None;
            return true;
        }
        let types_text = self.ctx.egui_wants_keyboard_input();
        let Some(session) = &mut self.model.session else { return false };
        if !is_pressed { session.key_up(code); return false; }
        if is_repeat || (types_text && code != KeyCode::Escape) { return session.is_controlling(); }
        let was_controlling = session.is_controlling();
        session.key_down(code);
        was_controlling || code == KeyCode::Escape
    }
}
