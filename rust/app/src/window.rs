//! The window of the game, the keyboard, and the mouse.

use crate::game::Game;
use crate::pad::Pad;
use crate::pointer::{self, Pointer};
use crate::screen::Screen;
use crate::session::{LEFT, MIDDLE, Panel, RIGHT};
use crate::settings;
use egui::ViewportId;
use glimmer_render::Renderer;
use std::sync::Arc;
use std::time::{Duration, Instant};
use wgpu::{CurrentSurfaceTexture, Instance, PresentMode, Surface, SurfaceConfiguration, TextureFormat};
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalSize, PhysicalPosition};
use winit::event::{DeviceEvent, DeviceId, ElementState, KeyEvent, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::PhysicalKey;
use winit::window::{Cursor, CursorGrabMode, CursorIcon, CustomCursor, Fullscreen, Icon, Window, WindowId};

/// Work for the main thread. The self-test sends it.
pub type Work = Box<dyn FnOnce(&mut Game, &mut Screen) + Send>;

struct View { window: Arc<Window>, surface: Surface<'static>, config: SurfaceConfiguration, screen: Screen, input: egui_winit::State, clear_cursor: Option<Cursor> }

pub struct App {
    pub game: Game,
    view: Option<View>,
    pad: Pad,
    is_focused: bool,
    is_captured: bool,
    /// The player controls the view with the places of the pointer, because the mouse gives no steps.
    uses_places: bool,
    pointer: Pointer,
    /// The last place of the pointer in the window.
    place: (f64, f64),
    is_full_screen: bool,
    /// The system did not give a picture the last time, for example because the window is not visible.
    is_hidden: bool,
    last_pad: Instant,
    problem: Option<String>,
    /// The game ends when the window is not in full screen, or at this time.
    #[cfg(target_os = "macos")]
    ending: Option<(u32, Instant)>,
}

fn icon() -> Option<Icon> {
    let picture = image::load_from_memory(include_bytes!("../assets/icon.png")).ok()?.into_rgba8();
    let (width, height) = picture.dimensions();
    Icon::from_rgba(picture.into_raw(), width, height).ok()
}

fn open_view(event_loop: &ActiveEventLoop, game: &Game) -> Result<View, String> {
    let attributes = Window::default_attributes().with_title("Glimmerdeep").with_inner_size(LogicalSize::new(1280.0, 760.0)).with_min_inner_size(LogicalSize::new(900.0, 560.0)).with_window_icon(icon());
    // The game does not use dropped files. On Windows, this function can stop the start of the game.
    #[cfg(windows)]
    let attributes = winit::platform::windows::WindowAttributesExtWindows::with_drag_and_drop(attributes, false);
    let window = Arc::new(event_loop.create_window(attributes).map_err(|e| e.to_string())?);
    let instance = Instance::default();
    let surface = instance.create_surface(window.clone()).map_err(|e| e.to_string())?;
    let (adapter, device, queue) = pollster::block_on(Renderer::device(&instance, Some(&surface)))?;
    let size = window.inner_size();
    let mut config = surface.get_default_config(&adapter, size.width.max(1), size.height.max(1)).ok_or("The window does not work with the graphics device.")?;
    // The interface needs a format without a change of the colors.
    let formats = surface.get_capabilities(&adapter).formats;
    if let Some(format) = formats.iter().find(|f| matches!(f, TextureFormat::Bgra8Unorm | TextureFormat::Rgba8Unorm)) { config.format = *format; }
    config.present_mode = PresentMode::AutoVsync;
    surface.configure(&device, &config);
    let input = egui_winit::State::new(game.ctx.clone(), ViewportId::ROOT, &window, Some(window.scale_factor() as f32), None, Some(device.limits().max_texture_dimension_2d as usize));
    let clear_cursor = CustomCursor::from_rgba(vec![0; 32 * 32 * 4], 32, 32, 0, 0).ok().map(|source| Cursor::Custom(event_loop.create_custom_cursor(source)));
    Ok(View { window, surface, screen: Screen::new(device, queue, config.format), config, input, clear_cursor })
}

impl App {
    pub fn new(game: Game) -> Self {
        Self { game, view: None, pad: Pad::default(), is_focused: true, is_captured: false, uses_places: false, pointer: Pointer::default(), place: (0.0, 0.0), is_full_screen: false, is_hidden: false, last_pad: Instant::now(), problem: None, #[cfg(target_os = "macos")] ending: None }
    }

    /// Opens the window, and returns when the player closes it.
    pub fn run(mut self, event_loop: EventLoop<Work>) -> Result<(), String> {
        event_loop.run_app(&mut self).map_err(|e| e.to_string())?;
        self.problem.map_or(Ok(()), Err)
    }

    /// Ends the game. On macOS, the window leaves full screen first.
    fn end(&mut self, event_loop: &ActiveEventLoop) {
        #[cfg(target_os = "macos")]
        if let Some(view) = self.view.as_ref().filter(|v| v.window.fullscreen().is_some()) {
            if self.ending.is_none() {
                self.ending = Some((crate::mac::full_screen_exits(), Instant::now() + Duration::from_secs(4)));
                // The world goes into its file during the animation.
                self.game.model.leave(None);
                view.window.set_fullscreen(None);
            }
            return;
        }
        #[cfg(target_os = "macos")]
        if self.ending.is_some() { return; }
        event_loop.exit();
    }

    fn capture_mouse(&mut self) {
        let Some(view) = &self.view else { return };
        let wanted = self.is_focused && self.game.is_controlling();
        let uses_places = wanted && pointer::gives_places();
        if wanted == self.is_captured && uses_places == self.uses_places { return; }
        if self.uses_places { view.window.set_cursor(CursorIcon::Default); }
        (self.is_captured, self.uses_places) = (wanted, uses_places);
        if uses_places {
            // Remote Desktop moves the pointer only when it has a picture and no lock, so the game gives it a clear picture.
            view.window.set_cursor_visible(view.clear_cursor.is_some());
            if let Some(cursor) = &view.clear_cursor { view.window.set_cursor(cursor.clone()); }
            let _ = view.window.set_cursor_grab(CursorGrabMode::Confined);
            let (x, y) = self.pointer.start(self.place, (view.config.width as f64, view.config.height as f64), self.game.now());
            let _ = view.window.set_cursor_position(PhysicalPosition::new(x, y));
            return;
        }
        if wanted {
            // The pointer goes to the center, so a click cannot select a different window.
            let _ = view.window.set_cursor_position(PhysicalPosition::new(view.config.width / 2, view.config.height / 2));
            let _ = view.window.set_cursor_grab(CursorGrabMode::Locked).or_else(|_| view.window.set_cursor_grab(CursorGrabMode::Confined));
        } else { let _ = view.window.set_cursor_grab(CursorGrabMode::None); }
        view.window.set_cursor_visible(!wanted);
    }

    fn draw(&mut self) {
        let Some(view) = &mut self.view else { return };
        let is_full_screen = settings::read(|s| s.is_full_screen);
        #[cfg(target_os = "macos")]
        let is_full_screen = if self.ending.is_some() { self.is_full_screen } else { is_full_screen };
        if is_full_screen != self.is_full_screen {
            self.is_full_screen = is_full_screen;
            view.window.set_fullscreen(is_full_screen.then_some(Fullscreen::Borderless(None)));
        }
        let time = self.last_pad.elapsed().as_secs_f64().min(0.1);
        self.last_pad = Instant::now();
        let events = self.pad.update(&mut self.game, self.is_focused, time);
        if !events.is_empty() && let Some(place) = self.pad.pointer() {
            let points = self.game.ctx.pixels_per_point();
            let _ = view.window.set_cursor_position(PhysicalPosition::new(place.x * points, place.y * points));
        }
        view.input.egui_input_mut().events.extend(events);
        if self.uses_places && let Some(session) = self.game.session() {
            let (x, y) = self.pointer.turn((view.config.width as f64, view.config.height as f64), time);
            session.look(x, y);
        }

        let texture = match view.surface.get_current_texture() {
            CurrentSurfaceTexture::Success(texture) => texture,
            CurrentSurfaceTexture::Suboptimal(texture) => {
                drop(texture);
                view.surface.configure(&view.screen.device, &view.config);
                return;
            }
            CurrentSurfaceTexture::Outdated | CurrentSurfaceTexture::Lost => {
                view.surface.configure(&view.screen.device, &view.config);
                self.is_hidden = true;
                return;
            }
            _ => { self.is_hidden = true; return; }
        };
        self.is_hidden = false;
        self.game.size = (view.config.width, view.config.height);
        self.game.points = view.window.scale_factor() as f32;
        if self.is_captured { self.game.ctx.set_cursor_icon(egui::CursorIcon::None); }
        let input = view.input.take_egui_input(&view.window);
        let output = self.game.frame(input, &mut view.screen, &texture.texture.create_view(&Default::default()));
        view.window.pre_present_notify();
        view.screen.queue.present(texture);
        if !self.is_captured { view.input.handle_platform_output(&view.window, output); }
        self.capture_mouse();
    }

    fn key(&mut self, event: &KeyEvent) -> bool {
        let PhysicalKey::Code(code) = event.physical_key else { return self.is_captured };
        self.game.key(code, &event.logical_key, event.state == ElementState::Pressed, event.repeat) || self.is_captured
    }

    /// Turns the view when the mouse gives only the place of the pointer.
    fn follow(&mut self) {
        let Some(view) = &self.view else { return };
        let ((x, y), target) = self.pointer.moved(self.place, (view.config.width as f64, view.config.height as f64), self.game.now());
        if let Some((x, y)) = target { let _ = view.window.set_cursor_position(PhysicalPosition::new(x, y)); }
        if let Some(session) = self.game.session() { session.look(x, y); }
    }

    /// Gives the events of the mouse to the player. Returns false when the interface must get the event.
    fn mouse(&mut self, event: &WindowEvent) -> bool {
        let is_captured = self.is_captured;
        if let WindowEvent::CursorMoved { position, .. } = event {
            self.place = (position.x, position.y);
            if self.uses_places { self.follow(); }
            return is_captured;
        }
        let Some(session) = self.game.session() else { return false };
        match event {
            WindowEvent::MouseInput { state, button, .. } => {
                let button = match button { MouseButton::Left => LEFT, MouseButton::Right => RIGHT, MouseButton::Middle => MIDDLE, _ => return is_captured };
                if *state == ElementState::Released { session.button_up(button); } else if is_captured { session.button_down(button); }
                is_captured
            }
            WindowEvent::MouseWheel { delta, .. } if is_captured => {
                session.scroll(match delta { MouseScrollDelta::LineDelta(_, y) => *y as f64, MouseScrollDelta::PixelDelta(place) => place.y / 60.0 });
                true
            }
            _ => false,
        }
    }
}

impl ApplicationHandler<Work> for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.view.is_some() { return; }
        #[cfg(target_os = "macos")]
        crate::mac::prepare();
        match open_view(event_loop, &self.game) {
            Ok(view) => self.view = Some(view),
            Err(problem) => { self.problem = Some(problem); event_loop.exit(); }
        }
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, work: Work) {
        if let Some(view) = &mut self.view { work(&mut self.game, &mut view.screen); }
        if self.game.wants_exit { event_loop.exit(); }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let is_used = match &event {
            WindowEvent::CloseRequested => return self.end(event_loop),
            WindowEvent::RedrawRequested => return self.draw(),
            WindowEvent::Resized(size) => {
                if let Some(view) = self.view.as_mut().filter(|_| size.width > 0 && size.height > 0) {
                    (view.config.width, view.config.height) = (size.width, size.height);
                    view.surface.configure(&view.screen.device, &view.config);
                }
                false
            }
            WindowEvent::Focused(is_focused) => {
                self.is_focused = *is_focused;
                // The game waits when the player goes to a different window.
                if !is_focused && self.game.is_controlling() && let Some(session) = self.game.session() { session.open(Panel::Pause); }
                self.capture_mouse();
                false
            }
            WindowEvent::KeyboardInput { event, is_synthetic: false, .. } => self.key(event),
            WindowEvent::KeyboardInput { .. } => true,
            other => self.mouse(other),
        };
        if !is_used && let Some(view) = &mut self.view { let _ = view.input.on_window_event(&view.window, &event); }
        self.capture_mouse();
    }

    fn device_event(&mut self, _: &ActiveEventLoop, _: DeviceId, event: DeviceEvent) {
        if let DeviceEvent::MouseMotion { delta: (x, y) } = event && self.is_captured && !self.uses_places && let Some(session) = self.game.session() { session.look(x, y); }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        #[cfg(target_os = "macos")]
        if self.ending.is_some_and(|(exits, limit)| crate::mac::full_screen_exits() != exits || Instant::now() > limit) { return event_loop.exit(); }
        #[cfg(target_os = "macos")]
        if crate::mac::wants_quit() { self.end(event_loop); }
        let Some(view) = &mut self.view else { return };
        // The game continues when the window is not visible, because this player can be the host.
        if self.game.now() - self.game.last_update > 0.25 { self.game.update(&mut view.screen); }
        let is_quiet = self.is_hidden || self.game.model.session.is_none();
        view.window.request_redraw();
        event_loop.set_control_flow(if is_quiet { ControlFlow::WaitUntil(Instant::now() + Duration::from_millis(33)) } else { ControlFlow::Poll });
    }

    fn exiting(&mut self, _: &ActiveEventLoop) { self.game.model.finish(); }
}
