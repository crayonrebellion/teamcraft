//! Draws the world and the interface into one texture.

use crate::timer::Timer;
use egui::{ClippedPrimitive, TexturesDelta};
use egui_wgpu::{RendererOptions, ScreenDescriptor};
use teamcraft_render::{Picture, Renderer};
use image::RgbaImage;
use wgpu::*;

pub struct Screen { pub device: Device, pub queue: Queue, pub format: TextureFormat, pub renderer: Renderer, pub timer: Option<Timer>, /// The largest number of pixels in the scene.
    pub largest_scene: f32, ui: egui_wgpu::Renderer }

/// The shapes of the interface for one picture.
pub struct Interface { pub shapes: Vec<ClippedPrimitive>, pub textures: TexturesDelta, pub points: f32 }

/// The scene has a maximum of this number of pixels, so large screens stay fast.
const LARGEST_SCENE: f32 = 3_700_000.0;
/// Remote Desktop sends the pictures as a video, so a sharper scene is not visible there.
pub const REMOTE_SCENE: f32 = 2_100_000.0;

impl Screen {
    pub fn new(device: Device, queue: Queue, format: TextureFormat) -> Self {
        let (renderer, ui) = (Renderer::new(&device, &queue, format), egui_wgpu::Renderer::new(&device, format, RendererOptions::default()));
        let timer = Timer::new(&device, &queue);
        Self { device, queue, format, renderer, timer, largest_scene: LARGEST_SCENE, ui }
    }

    /// Starts a graphics device, and makes sure that it accepts all the programs of the game.
    pub fn open(adapter: &Adapter, format: TextureFormat) -> Result<Self, String> {
        let (device, queue) = pollster::block_on(Renderer::open(adapter))?;
        let (incorrect, internal) = (device.push_error_scope(ErrorFilter::Validation), device.push_error_scope(ErrorFilter::Internal));
        let screen = Self::new(device.clone(), queue, format);
        let problems = [pollster::block_on(internal.pop()), pollster::block_on(incorrect.pop())];
        problems.into_iter().flatten().next().map_or(Ok(screen), |problem| Err(problem.to_string()))
    }

    /// Opens the graphics device without a window.
    pub fn without_window() -> Result<Self, String> {
        let (_, device, queue) = pollster::block_on(Renderer::device(&Instance::default(), None))?;
        Ok(Self::new(device, queue, TextureFormat::Rgba8Unorm))
    }

    pub fn draw(&mut self, picture: Option<&Picture>, mut interface: Interface, view: &TextureView, size: (u32, u32)) {
        let mut encoder = self.device.create_command_encoder(&Default::default());
        let times = self.timer.as_mut().filter(|_| picture.is_some()).and_then(|t| t.start()).cloned();
        self.renderer.start_time = times.clone();
        if let Some(picture) = picture {
            self.renderer.scale = (self.largest_scene / (size.0 * size.1) as f32).sqrt().min(1.0);
            self.renderer.draw(picture, view, size, &mut encoder);
        }
        for (id, changes) in interface.textures.set.iter().flat_map(|(id, list)| list.iter().map(move |c| (id, c))) { self.ui.update_texture(&self.device, &self.queue, *id, changes); }
        let screen = ScreenDescriptor { size_in_pixels: [size.0, size.1], pixels_per_point: interface.points };
        let mut commands = self.ui.update_buffers(&self.device, &self.queue, &mut encoder, &interface.shapes, &screen);
        {
            let load = if picture.is_some() { LoadOp::Load } else { LoadOp::Clear(Color::BLACK) };
            let color = RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops: Operations { load, store: StoreOp::Store } };
            let timestamp_writes = times.as_ref().map(|query_set| RenderPassTimestampWrites { query_set, beginning_of_pass_write_index: None, end_of_pass_write_index: Some(1) });
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor { label: Some("interface"), color_attachments: &[Some(color)], timestamp_writes, ..Default::default() }).forget_lifetime();
            self.ui.render(&mut pass, &interface.shapes, &screen);
        }
        let timer = self.timer.as_ref().filter(|_| times.is_some());
        if let Some(timer) = timer { timer.finish(&mut encoder); }
        commands.push(encoder.finish());
        self.queue.submit(commands);
        if let Some(timer) = timer { timer.ask(); }
        for id in &interface.textures.free { self.ui.free_texture(id); }
        interface.textures.clear();
    }

    /// Draws one picture and copies it from the graphics device.
    pub fn capture(&mut self, picture: Option<&Picture>, interface: Interface, (width, height): (u32, u32)) -> Result<RgbaImage, String> {
        let extent = Extent3d { width, height, depth_or_array_layers: 1 };
        let texture = self.device.create_texture(&TextureDescriptor {
            label: None, size: extent, mip_level_count: 1, sample_count: 1, dimension: TextureDimension::D2, format: self.format,
            usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC, view_formats: &[],
        });
        self.draw(picture, interface, &texture.create_view(&Default::default()), (width, height));
        let row = (width * 4).next_multiple_of(COPY_BYTES_PER_ROW_ALIGNMENT);
        let buffer = self.device.create_buffer(&BufferDescriptor { label: None, size: row as u64 * height as u64, usage: BufferUsages::MAP_READ | BufferUsages::COPY_DST, mapped_at_creation: false });
        let mut encoder = self.device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(texture.as_image_copy(), TexelCopyBufferInfo { buffer: &buffer, layout: TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None } }, extent);
        self.queue.submit([encoder.finish()]);
        buffer.map_async(MapMode::Read, .., |_| {});
        self.device.poll(PollType::wait_indefinitely()).map_err(|e| e.to_string())?;
        let data = buffer.get_mapped_range(..).map_err(|e| e.to_string())?;
        let mut bytes: Vec<u8> = data.chunks(row as usize).flat_map(|line| &line[..width as usize * 4]).copied().collect();
        if matches!(self.format, TextureFormat::Bgra8Unorm | TextureFormat::Bgra8UnormSrgb) { for pixel in bytes.chunks_mut(4) { pixel.swap(0, 2); } }
        for pixel in bytes.chunks_mut(4) { pixel[3] = 255; }
        RgbaImage::from_raw(width, height, bytes).ok_or_else(|| "The picture has an incorrect size.".into())
    }
}
