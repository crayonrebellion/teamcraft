//! Draws the world with the graphics system of the computer: Metal, Vulkan, or Direct3D 12.

use crate::camera::{Camera, Daylight, rows};
use crate::figures::{self, Shape};
use crate::mesher::{ColumnMesh, Quad};
use crate::paint::{FINE, SIZE, Style, TextureID, paint, paint_styled};
use bytemuck::{Pod, Zeroable, cast_slice};
use glam::{DVec3, Mat4, Vec3, Vec4};
use glimmer_rules::{BlockPosition, ColumnPosition, underglow};
use hashbrown::HashMap;
use rayon::prelude::*;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::num::NonZeroU64;
use std::ops::Range;
use wgpu::util::DeviceExt;
use wgpu::*;

const SCENE_FORMAT: TextureFormat = TextureFormat::Rgba16Float;
const DEPTH_FORMAT: TextureFormat = TextureFormat::Depth32Float;
const SAMPLES: u32 = 4;
const SHADOW_SIZE: u32 = 2048;
const SHADOW_RADIUS: f32 = 88.0;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Uniforms { matrices: [Mat4; 3], sun_direction: Vec4, sun_color: Vec4, ambient: Vec4, sky_top: Vec4, sky_horizon: Vec4, camera: Vec4, fog: Vec4, chosen: Vec4 }

/// The content of one picture. The overlays are shapes without a shadow, such as rain and the hand of the player.
#[derive(Clone, Copy)]
pub struct Picture<'a> {
    pub camera: Camera,
    pub daylight: Daylight,
    pub seconds: f32,
    pub is_underwater: bool,
    pub shapes: &'a [Shape],
    pub overlays: &'a [Shape],
    pub selected: Option<BlockPosition>,
    /// The progress of the work on the selected block, from 0 to 1.
    pub progress: f32,
}

impl Picture<'_> {
    pub fn new(camera: Camera, daylight: Daylight) -> Self {
        Self { camera, daylight, seconds: 12.0, is_underwater: false, shapes: &[], overlays: &[], selected: None, progress: 0.0 }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Statistics { pub quads: u32, pub draw_calls: u32 }

struct ColumnBuffers { solid: Option<Buffer>, water: Option<Buffer>, solid_ranges: Vec<Range<u32>>, water_ranges: Vec<Range<u32>> }

struct Targets { size: (u32, u32), samples: TextureView, depth: TextureView, scene: TextureView, group: BindGroup }

/// A buffer that becomes larger when it is necessary.
struct Growing { buffer: Buffer, usage: BufferUsages }

impl Growing {
    fn new(device: &Device, size: u64, usage: BufferUsages) -> Self {
        let usage = usage | BufferUsages::COPY_DST;
        Self { buffer: device.create_buffer(&BufferDescriptor { label: None, size, usage, mapped_at_creation: false }), usage }
    }
    /// Returns true when the buffer is new.
    fn write(&mut self, device: &Device, queue: &Queue, bytes: &[u8]) -> bool {
        let is_small = self.buffer.size() < bytes.len() as u64;
        if is_small { *self = Self::new(device, (bytes.len() as u64).next_power_of_two(), self.usage); }
        if !bytes.is_empty() { queue.write_buffer(&self.buffer, 0, bytes); }
        is_small
    }
}

pub struct Renderer {
    device: Device,
    queue: Queue,
    /// The distance in blocks where the fog hides the world.
    pub view_distance: f32,
    /// The part of the screen resolution that the scene uses. A slow computer can use a lower value.
    pub scale: f32,
    /// The first pass writes its start into place 0 of this set.
    pub start_time: Option<QuerySet>,
    pub statistics: Statistics,
    blocks: RenderPipeline,
    water: RenderPipeline,
    sky: RenderPipeline,
    shapes: RenderPipeline,
    block_shadows: RenderPipeline,
    shape_shadows: RenderPipeline,
    finish: RenderPipeline,
    uniforms: Buffer,
    world_group: BindGroup,
    world_layout: BindGroupLayout,
    paint_sampler: Sampler,
    style: Style,
    /// A different thread makes the pictures for this style.
    coming: Option<(Style, Receiver<TextureView>)>,
    shadow_group: BindGroup,
    shadow_map: TextureView,
    origin_layout: BindGroupLayout,
    origins: Growing,
    origin_group: BindGroup,
    origin_step: u32,
    finish_layout: BindGroupLayout,
    smooth: Sampler,
    box_points: Buffer,
    box_order: Buffer,
    shape_data: Growing,
    columns: HashMap<ColumnPosition, ColumnBuffers>,
    targets: Option<Targets>,
}

/// One draw command for a part of a column.
struct Draw { column: ColumnPosition, origin: u32, range: Range<u32> }

impl Renderer {
    /// Lists the graphics devices of the computer. The best device is first. A preferred system goes before the others.
    pub async fn adapters(instance: &Instance, surface: Option<&Surface<'_>>, preferred: Option<Backend>) -> Vec<Adapter> {
        let options = RequestAdapterOptions { power_preference: PowerPreference::HighPerformance, compatible_surface: surface, ..Default::default() };
        let mut adapters: Vec<Adapter> = instance.request_adapter(&options).await.into_iter().collect();
        let mut others = instance.enumerate_adapters(Backends::all()).await;
        others.retain(|a| surface.is_none_or(|s| a.is_surface_supported(s)));
        others.sort_by_key(|a| match a.get_info().device_type { DeviceType::DiscreteGpu => 0, DeviceType::IntegratedGpu => 1, DeviceType::VirtualGpu => 2, DeviceType::Other => 3, DeviceType::Cpu => 4 });
        adapters.extend(others);
        // A device in software is slow, so it stays behind the real devices.
        if preferred.is_some() { adapters.sort_by_key(|a| { let info = a.get_info(); (info.device_type == DeviceType::Cpu, Some(info.backend) != preferred) }); }
        adapters
    }

    /// Starts one graphics device.
    pub async fn open(adapter: &Adapter) -> Result<(Device, Queue), String> {
        let wanted = Features::DEPTH_CLIP_CONTROL | Features::TIMESTAMP_QUERY;
        let descriptor = DeviceDescriptor { label: Some("Glimmerdeep"), required_features: adapter.features() & wanted, required_limits: Limits::default().using_resolution(adapter.limits()), ..Default::default() };
        adapter.request_device(&descriptor).await.map_err(|problem| problem.to_string())
    }

    /// Selects the graphics device of the computer. If the best device does not start, the game tries the others.
    pub async fn device(instance: &Instance, surface: Option<&Surface<'_>>) -> Result<(Adapter, Device, Queue), String> {
        let mut problems = vec![];
        for adapter in Self::adapters(instance, surface, None).await {
            match Self::open(&adapter).await {
                Ok((device, queue)) => return Ok((adapter, device, queue)),
                Err(problem) => problems.push(Self::problem(&adapter, &problem)),
            }
        }
        Err(Self::no_device(&problems))
    }

    pub fn problem(adapter: &Adapter, problem: &str) -> String { let info = adapter.get_info(); format!("{} with {}: {problem}", info.name, info.backend) }

    pub fn no_device(problems: &[String]) -> String {
        if problems.is_empty() { "The game did not find a graphics device.".into() } else { format!("No graphics device started.\n{}", problems.join("\n")) }
    }

    pub fn new(device: &Device, queue: &Queue, output: TextureFormat) -> Self {
        let world = device.create_shader_module(ShaderModuleDescriptor { label: Some("shaders.wgsl and pencils.wgsl"), source: ShaderSource::Wgsl(concat!(include_str!("shaders.wgsl"), include_str!("pencils.wgsl")).into()) });
        let ending = device.create_shader_module(include_wgsl!("finish.wgsl"));
        let entry = |binding: u32, visibility: ShaderStages, ty: BindingType| BindGroupLayoutEntry { binding, visibility, ty, count: None };
        let layout = |entries: &[BindGroupLayoutEntry]| device.create_bind_group_layout(&BindGroupLayoutDescriptor { label: None, entries });
        let picture = |sample_type: TextureSampleType, view_dimension: TextureViewDimension| BindingType::Texture { sample_type, view_dimension, multisampled: false };
        let buffer = |has_dynamic_offset: bool, size: usize| BindingType::Buffer { ty: BufferBindingType::Uniform, has_dynamic_offset, min_binding_size: NonZeroU64::new(size as u64) };
        let float = TextureSampleType::Float { filterable: true };
        let (vertex, fragment) = (ShaderStages::VERTEX, ShaderStages::FRAGMENT);
        let world_layout = layout(&[
            entry(0, vertex | fragment, buffer(false, size_of::<Uniforms>())),
            entry(1, fragment, picture(float, TextureViewDimension::D2Array)),
            entry(2, fragment, BindingType::Sampler(SamplerBindingType::Filtering)),
        ]);
        let origin_layout = layout(&[entry(0, vertex, buffer(true, 16))]);
        let shadow_layout = layout(&[entry(0, fragment, picture(TextureSampleType::Depth, TextureViewDimension::D2)), entry(1, fragment, BindingType::Sampler(SamplerBindingType::Comparison))]);
        let finish_layout = layout(&[entry(0, fragment, picture(float, TextureViewDimension::D2)), entry(1, fragment, BindingType::Sampler(SamplerBindingType::Filtering))]);
        let pipes = |groups: &[Option<&BindGroupLayout>]| device.create_pipeline_layout(&PipelineLayoutDescriptor { label: None, bind_group_layouts: groups, immediate_size: 0 });
        let scene_pipes = pipes(&[Some(&world_layout), Some(&origin_layout), Some(&shadow_layout)]);
        let shadow_pipes = pipes(&[Some(&world_layout), Some(&origin_layout)]);
        let finish_pipes = pipes(&[Some(&finish_layout)]);

        let quads = [Some(VertexBufferLayout { array_stride: size_of::<Quad>() as u64, step_mode: VertexStepMode::Instance, attributes: &const { vertex_attr_array![0 => Uint32, 1 => Uint32, 2 => Uint32x4] } })];
        let boxes = [
            Some(VertexBufferLayout { array_stride: 24, step_mode: VertexStepMode::Vertex, attributes: &const { vertex_attr_array![0 => Float32x3, 1 => Float32x3] } }),
            Some(VertexBufferLayout { array_stride: 96, step_mode: VertexStepMode::Instance, attributes: &const { vertex_attr_array![2 => Float32x4, 3 => Float32x4, 4 => Float32x4, 5 => Float32x4, 6 => Float32x4, 7 => Float32x4] } }),
        ];
        type Buffers<'a> = &'a [Option<VertexBufferLayout<'a>>];
        let pipeline = |names: (&str, &str), buffers: Buffers, topology: PrimitiveTopology, cull_mode: Option<Face>, depth: (CompareFunction, bool), blend: Option<BlendState>| {
            device.create_render_pipeline(&RenderPipelineDescriptor {
                label: Some(names.1), layout: Some(&scene_pipes),
                vertex: VertexState { module: &world, entry_point: Some(names.0), compilation_options: Default::default(), buffers },
                primitive: PrimitiveState { topology, cull_mode, ..Default::default() },
                depth_stencil: Some(DepthStencilState { format: DEPTH_FORMAT, depth_write_enabled: Some(depth.1), depth_compare: Some(depth.0), stencil: Default::default(), bias: Default::default() }),
                multisample: MultisampleState { count: SAMPLES, ..Default::default() },
                fragment: Some(FragmentState { module: &world, entry_point: Some(names.1), compilation_options: Default::default(), targets: &[Some(ColorTargetState { format: SCENE_FORMAT, blend, write_mask: ColorWrites::ALL })] }),
                multiview_mask: None, cache: None,
            })
        };
        let unclipped_depth = device.features().contains(Features::DEPTH_CLIP_CONTROL);
        let shadow_pipeline = |name: &str, fragment: Option<&str>, buffers: Buffers, topology: PrimitiveTopology| {
            device.create_render_pipeline(&RenderPipelineDescriptor {
                label: Some(name), layout: Some(&shadow_pipes),
                vertex: VertexState { module: &world, entry_point: Some(name), compilation_options: Default::default(), buffers },
                primitive: PrimitiveState { topology, unclipped_depth, ..Default::default() },
                depth_stencil: Some(DepthStencilState { format: DEPTH_FORMAT, depth_write_enabled: Some(true), depth_compare: Some(CompareFunction::Less), stencil: Default::default(), bias: DepthBiasState { constant: 2, slope_scale: 2.2, clamp: 0.02 } }),
                multisample: Default::default(),
                fragment: fragment.map(|name| FragmentState { module: &world, entry_point: Some(name), compilation_options: Default::default(), targets: &[] }),
                multiview_mask: None, cache: None,
            })
        };
        let (strip, list) = (PrimitiveTopology::TriangleStrip, PrimitiveTopology::TriangleList);
        let finish = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("finish"), layout: Some(&finish_pipes),
            vertex: VertexState { module: &ending, entry_point: Some("screen_vertex"), compilation_options: Default::default(), buffers: &[] },
            primitive: Default::default(), depth_stencil: None, multisample: Default::default(),
            fragment: Some(FragmentState { module: &ending, entry_point: Some(if output.is_srgb() { "finish_linear" } else { "finish_encoded" }), compilation_options: Default::default(), targets: &[Some(output.into())] }),
            multiview_mask: None, cache: None,
        });

        let uniforms = device.create_buffer(&BufferDescriptor { label: Some("uniforms"), size: size_of::<Uniforms>() as u64, usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST, mapped_at_creation: false });
        let paints = make_textures(device, queue, Style::default());
        let filter = SamplerDescriptor { mag_filter: FilterMode::Linear, min_filter: FilterMode::Linear, mipmap_filter: MipmapFilterMode::Linear, ..Default::default() };
        let paint_sampler = device.create_sampler(&SamplerDescriptor { address_mode_u: AddressMode::Repeat, address_mode_v: AddressMode::Repeat, anisotropy_clamp: 4, ..filter.clone() });
        let smooth = device.create_sampler(&filter);
        let compare = device.create_sampler(&SamplerDescriptor { compare: Some(CompareFunction::LessEqual), ..filter });
        let shadow_map = make_target(device, DEPTH_FORMAT, (SHADOW_SIZE, SHADOW_SIZE), 1);
        let group = |layout: &BindGroupLayout, items: &[BindingResource]| {
            let entries: Vec<_> = items.iter().enumerate().map(|(i, resource)| BindGroupEntry { binding: i as u32, resource: resource.clone() }).collect();
            device.create_bind_group(&BindGroupDescriptor { label: None, layout, entries: &entries })
        };
        let origins = Growing::new(device, 1 << 16, BufferUsages::UNIFORM);
        let (points, order) = box_model();
        let fixed = |contents: &[u8], usage: BufferUsages| device.create_buffer_init(&util::BufferInitDescriptor { label: None, contents, usage });
        Self {
            blocks: pipeline(("block_vertex", "block_fragment"), &quads, strip, Some(Face::Back), (CompareFunction::Greater, true), None),
            water: pipeline(("block_vertex", "water_fragment"), &quads, strip, None, (CompareFunction::Greater, false), Some(BlendState::ALPHA_BLENDING)),
            sky: pipeline(("screen_vertex", "sky_fragment"), &[], list, None, (CompareFunction::Equal, false), None),
            shapes: pipeline(("shape_vertex", "shape_fragment"), &boxes, list, None, (CompareFunction::Greater, true), None),
            block_shadows: shadow_pipeline("shadow_vertex", Some("shadow_fragment"), &quads, strip),
            shape_shadows: shadow_pipeline("shape_shadow_vertex", None, &boxes, list),
            finish,
            world_group: group(&world_layout, &[uniforms.as_entire_binding(), BindingResource::TextureView(&paints), BindingResource::Sampler(&paint_sampler)]),
            world_layout, paint_sampler, style: Style::default(), coming: None,
            shadow_group: group(&shadow_layout, &[BindingResource::TextureView(&shadow_map), BindingResource::Sampler(&compare)]),
            origin_group: origin_group(device, &origin_layout, &origins.buffer),
            origin_step: device.limits().min_uniform_buffer_offset_alignment.max(16),
            box_points: fixed(cast_slice(&points), BufferUsages::VERTEX), box_order: fixed(cast_slice(&order), BufferUsages::INDEX),
            shape_data: Growing::new(device, 1 << 16, BufferUsages::VERTEX),
            device: device.clone(), queue: queue.clone(), view_distance: 192.0, scale: 1.0, start_time: None, statistics: Statistics::default(),
            uniforms, shadow_map, origin_layout, origins, finish_layout, smooth, columns: HashMap::new(), targets: None,
        }
    }

    // MARK: World data

    pub fn set_mesh(&mut self, mesh: ColumnMesh, position: ColumnPosition) {
        let buffer = |quads: &[Quad]| (!quads.is_empty()).then(|| self.device.create_buffer_init(&util::BufferInitDescriptor { label: Some("column"), contents: cast_slice(quads), usage: BufferUsages::VERTEX }));
        let buffers = ColumnBuffers { solid: buffer(&mesh.solid), water: buffer(&mesh.water), solid_ranges: mesh.solid_ranges, water_ranges: mesh.water_ranges };
        self.columns.insert(position, buffers);
    }

    pub fn remove_mesh(&mut self, position: ColumnPosition) { self.columns.remove(&position); }
    pub fn remove_all(&mut self) { self.columns.clear(); }
    pub fn has_mesh(&self, position: ColumnPosition) -> bool { self.columns.contains_key(&position) }
    pub fn column_count(&self) -> usize { self.columns.len() }

    /// Changes the pictures of all blocks and figures.
    pub fn set_style(&mut self, style: Style) {
        if style == self.style { return; }
        let paints = make_textures(&self.device, &self.queue, style);
        self.use_textures(style, &paints);
    }

    pub fn style(&self) -> Style { self.style }

    /// Asks for a style while the game continues. The game calls this for each picture. The style changes when its pictures are ready.
    pub fn request_style(&mut self, wanted: Style) {
        if let Some((style, receiver)) = &self.coming {
            match receiver.try_recv() {
                Ok(paints) => { let style = *style; self.coming = None; if style == wanted { self.use_textures(style, &paints); } }
                Err(TryRecvError::Empty) => return,
                Err(TryRecvError::Disconnected) => self.coming = None,
            }
        }
        if wanted == self.style { return; }
        // These styles use the same pictures, and only the shader is different.
        if wanted.has_squares() && self.style.has_squares() { self.style = wanted; return; }
        let (sender, receiver) = channel();
        let (device, queue) = (self.device.clone(), self.queue.clone());
        std::thread::spawn(move || { let _ = sender.send(make_textures(&device, &queue, wanted)); });
        self.coming = Some((wanted, receiver));
    }

    fn use_textures(&mut self, style: Style, paints: &TextureView) {
        self.style = style;
        self.world_group = self.device.create_bind_group(&BindGroupDescriptor { label: None, layout: &self.world_layout, entries: &[
            BindGroupEntry { binding: 0, resource: self.uniforms.as_entire_binding() },
            BindGroupEntry { binding: 1, resource: BindingResource::TextureView(paints) },
            BindGroupEntry { binding: 2, resource: BindingResource::Sampler(&self.paint_sampler) },
        ] });
    }

    // MARK: Drawing

    pub fn draw(&mut self, picture: &Picture, output: &TextureView, size: (u32, u32), encoder: &mut CommandEncoder) {
        self.prepare_targets(size);
        self.statistics = Statistics::default();
        let (camera, daylight, mut colors) = (&picture.camera, &picture.daylight, picture.daylight.colors());
        if let Some([sun, ambient, horizon, top]) = self.style.mood().filter(|_| !daylight.is_underglow) {
            let day = (1.0 - colors.stars).clamp(0.0, 1.0) * (1.0 - daylight.clouds);
            colors.sun *= sun;
            colors.ambient *= ambient;
            colors.horizon = colors.horizon.lerp(horizon, day * 0.85);
            colors.top = colors.top.lerp(top, day * 0.85);
        }
        let matrix = camera.view_projection(size.0 as f32 / size.1 as f32);
        let shadow_matrix = shadow_matrix(camera, colors.direction);
        // The numbers in the Underglow are large, so the shader gets a smaller position.
        let center = if underglow::contains_x(camera.position.x) { underglow::CENTER.x as f64 } else { 0.0 };
        let uniforms = Uniforms {
            matrices: [matrix, matrix.inverse(), shadow_matrix],
            sun_direction: colors.direction.extend(0.94), sun_color: colors.sun.extend(self.style as u8 as f32), ambient: colors.ambient.extend(daylight.night_sight),
            sky_top: colors.top.extend(0.0), sky_horizon: colors.horizon.extend(colors.stars),
            camera: (camera.position - DVec3::X * center).as_vec3().extend(picture.seconds),
            fog: Vec4::new(self.view_distance * if daylight.is_underglow { 0.35 } else { 0.62 - daylight.clouds * 0.25 }, self.view_distance * 0.97, picture.is_underwater as u8 as f32, daylight.clouds),
            chosen: picture.selected.map_or(Vec4::ZERO, |p| (p.corner() - camera.position).as_vec3().extend(1.0 + picture.progress)),
        };
        self.queue.write_buffer(&self.uniforms, 0, bytemuck::bytes_of(&uniforms));

        let data: Vec<Vec4> = picture.shapes.iter().chain(picture.overlays).flat_map(|s| {
            [s.axes.x_axis.extend(s.skin as u8 as f32), s.axes.y_axis.extend(s.grain), s.axes.z_axis.extend(s.seed), (s.position - camera.position).as_vec3().extend(s.glow), s.color.extend(figures::packed(s.mark)), s.light]
        }).collect();
        self.shape_data.write(&self.device, &self.queue, cast_slice(&data));
        let (shape_count, all_count) = (picture.shapes.len() as u32, (picture.shapes.len() + picture.overlays.len()) as u32);

        // Solid blocks go from near to far. Water goes from far to near.
        let mut order: Vec<_> = self.columns.keys().map(|p| {
            let (x, z) = (p.x as f64 * 32.0 - camera.position.x, p.z as f64 * 32.0 - camera.position.z);
            (*p, Vec3::new(x as f32, -camera.position.y as f32, z as f32), (x + 16.0).powi(2) + (z + 16.0).powi(2))
        }).collect();
        order.sort_by(|a, b| a.2.total_cmp(&b.2));
        let mut origins = vec![0u8; order.len() * self.origin_step as usize];
        for (i, item) in order.iter().enumerate() { origins[i * self.origin_step as usize..][..16].copy_from_slice(bytemuck::bytes_of(&item.1.extend(0.0))); }
        if self.origins.write(&self.device, &self.queue, &origins) { self.origin_group = origin_group(&self.device, &self.origin_layout, &self.origins.buffer); }

        let shadow_draws = self.visible(&order, &planes(shadow_matrix), false);
        let planes = planes(matrix);
        let solid_draws = self.visible(&order, &planes, false);
        order.iter_mut().enumerate().for_each(|(i, o)| o.2 = i as f64);
        order.reverse();
        let water_draws = self.visible(&order, &planes, true);

        let depth = |view, load, store| Some(RenderPassDepthStencilAttachment { view, depth_ops: Some(Operations { load: LoadOp::Clear(load), store }), stencil_ops: None });
        {
            let timestamp_writes = self.start_time.as_ref().map(|query_set| RenderPassTimestampWrites { query_set, beginning_of_pass_write_index: Some(0), end_of_pass_write_index: None });
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor { timestamp_writes, label: Some("shadows"), depth_stencil_attachment: depth(&self.shadow_map, 1.0, StoreOp::Store), ..Default::default() });
            pass.set_bind_group(0, &self.world_group, &[]);
            pass.set_pipeline(&self.block_shadows);
            self.draw_columns(&mut pass, &shadow_draws, false);
            pass.set_bind_group(1, &self.origin_group, &[0]);
            pass.set_pipeline(&self.shape_shadows);
            self.draw_shapes(&mut pass, shape_count);
        }
        let targets = self.targets.as_ref().unwrap();
        {
            let color = RenderPassColorAttachment { view: &targets.samples, depth_slice: None, resolve_target: Some(&targets.scene), ops: Operations { load: LoadOp::Clear(Color::BLACK), store: StoreOp::Discard } };
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor { label: Some("scene"), color_attachments: &[Some(color)], depth_stencil_attachment: depth(&targets.depth, 0.0, StoreOp::Discard), ..Default::default() });
            pass.set_bind_group(0, &self.world_group, &[]);
            pass.set_bind_group(1, &self.origin_group, &[0]);
            pass.set_bind_group(2, &self.shadow_group, &[]);
            pass.set_pipeline(&self.blocks);
            self.draw_columns(&mut pass, &solid_draws, false);
            pass.set_pipeline(&self.shapes);
            self.draw_shapes(&mut pass, all_count);
            pass.set_pipeline(&self.sky);
            pass.draw(0..3, 0..1);
            pass.set_pipeline(&self.water);
            self.draw_columns(&mut pass, &water_draws, true);
        }
        let color = RenderPassColorAttachment { view: output, depth_slice: None, resolve_target: None, ops: Operations { load: LoadOp::Clear(Color::BLACK), store: StoreOp::Store } };
        let mut pass = encoder.begin_render_pass(&RenderPassDescriptor { label: Some("finish"), color_attachments: &[Some(color)], ..Default::default() });
        pass.set_pipeline(&self.finish);
        pass.set_bind_group(0, &targets.group, &[]);
        pass.draw(0..3, 0..1);
        drop(pass);
        for draw in shadow_draws.iter().chain(&solid_draws).chain(&water_draws) {
            self.statistics.quads += draw.range.len() as u32;
            self.statistics.draw_calls += 1;
        }
    }

    fn visible(&self, order: &[(ColumnPosition, Vec3, f64)], planes: &[Vec4; 4], is_water: bool) -> Vec<Draw> {
        let mut draws = vec![];
        for (index, (position, origin, slot)) in order.iter().enumerate() {
            let column = &self.columns[position];
            let ranges = if is_water { &column.water_ranges } else { &column.solid_ranges };
            let slot = if is_water { *slot as u32 } else { index as u32 };
            for (section, range) in ranges.iter().enumerate() {
                let low = *origin + Vec3::Y * (section * 32) as f32;
                if !range.is_empty() && is_visible(low, low + 32.0, planes) { draws.push(Draw { column: *position, origin: slot * self.origin_step, range: range.clone() }); }
            }
        }
        draws
    }

    fn draw_columns(&self, pass: &mut RenderPass, draws: &[Draw], is_water: bool) {
        let mut bound = None;
        for draw in draws {
            if bound != Some(draw.column) {
                let column = &self.columns[&draw.column];
                let Some(buffer) = (if is_water { &column.water } else { &column.solid }) else { continue };
                pass.set_vertex_buffer(0, buffer.slice(..));
                pass.set_bind_group(1, &self.origin_group, &[draw.origin]);
                bound = Some(draw.column);
            }
            pass.draw(0..4, draw.range.clone());
        }
    }

    fn draw_shapes(&self, pass: &mut RenderPass, count: u32) {
        if count == 0 { return; }
        pass.set_vertex_buffer(0, self.box_points.slice(..));
        pass.set_vertex_buffer(1, self.shape_data.buffer.slice(..));
        pass.set_index_buffer(self.box_order.slice(..), IndexFormat::Uint16);
        pass.draw_indexed(0..36, 0, 0..count);
    }

    fn prepare_targets(&mut self, output: (u32, u32)) {
        let size = ((output.0 as f32 * self.scale).round().max(1.0) as u32, (output.1 as f32 * self.scale).round().max(1.0) as u32);
        if self.targets.as_ref().is_some_and(|t| t.size == size) { return; }
        let scene = make_target(&self.device, SCENE_FORMAT, size, 1);
        let entries = [BindGroupEntry { binding: 0, resource: BindingResource::TextureView(&scene) }, BindGroupEntry { binding: 1, resource: BindingResource::Sampler(&self.smooth) }];
        let group = self.device.create_bind_group(&BindGroupDescriptor { label: None, layout: &self.finish_layout, entries: &entries });
        self.targets = Some(Targets { size, samples: make_target(&self.device, SCENE_FORMAT, size, SAMPLES), depth: make_target(&self.device, DEPTH_FORMAT, size, SAMPLES), scene, group });
    }

    /// Draws one picture without a window.
    pub fn snapshot(&mut self, picture: &Picture, width: u32, height: u32) -> Result<image::RgbaImage, String> {
        let extent = Extent3d { width, height, depth_or_array_layers: 1 };
        let texture = self.device.create_texture(&TextureDescriptor { label: None, size: extent, mip_level_count: 1, sample_count: 1, dimension: TextureDimension::D2, format: TextureFormat::Rgba8UnormSrgb, usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC, view_formats: &[] });
        let row = (width * 4).next_multiple_of(COPY_BYTES_PER_ROW_ALIGNMENT);
        let buffer = self.device.create_buffer(&BufferDescriptor { label: None, size: row as u64 * height as u64, usage: BufferUsages::MAP_READ | BufferUsages::COPY_DST, mapped_at_creation: false });
        let mut encoder = self.device.create_command_encoder(&Default::default());
        self.draw(picture, &texture.create_view(&Default::default()), (width, height), &mut encoder);
        encoder.copy_texture_to_buffer(texture.as_image_copy(), TexelCopyBufferInfo { buffer: &buffer, layout: TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None } }, extent);
        self.queue.submit([encoder.finish()]);
        buffer.map_async(MapMode::Read, .., |_| {});
        self.device.poll(PollType::wait_indefinitely()).map_err(|e| e.to_string())?;
        let data = buffer.get_mapped_range(..).map_err(|e| e.to_string())?;
        let bytes: Vec<u8> = data.chunks(row as usize).flat_map(|line| &line[..width as usize * 4]).copied().collect();
        image::RgbaImage::from_raw(width, height, bytes).ok_or_else(|| "The picture has an incorrect size.".into())
    }
}

fn origin_group(device: &Device, layout: &BindGroupLayout, buffer: &Buffer) -> BindGroup {
    let resource = BindingResource::Buffer(BufferBinding { buffer, offset: 0, size: NonZeroU64::new(16) });
    device.create_bind_group(&BindGroupDescriptor { label: None, layout, entries: &[BindGroupEntry { binding: 0, resource }] })
}

fn make_target(device: &Device, format: TextureFormat, (width, height): (u32, u32), sample_count: u32) -> TextureView {
    let usage = if sample_count > 1 { TextureUsages::RENDER_ATTACHMENT } else { TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING };
    device.create_texture(&TextureDescriptor { label: None, size: Extent3d { width, height, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count, dimension: TextureDimension::D2, format, usage, view_formats: &[] }).create_view(&Default::default())
}

/// Paints all block pictures. The smaller copies use the mean of the light, and not the mean of the screen values.
fn make_textures(device: &Device, queue: &Queue, style: Style) -> TextureView {
    let wide = if style.has_squares() { SIZE as usize } else { FINE };
    let levels = wide.ilog2() + 1;
    let layers: Vec<Vec<u8>> = TextureID::ALL.par_iter().map(|id| {
        let (mut all, mut level, mut size) = (if style.has_squares() { paint(*id) } else { paint_styled(*id, style) }, vec![], wide);
        level.extend(all.chunks(4).map(|c| Vec4::new(light(c[0]), light(c[1]), light(c[2]), c[3] as f32 / 255.0)));
        while size > 1 {
            size /= 2;
            level = (0..size * size).map(|i| {
                let first = (i % size + i / size * size * 2) * 2;
                (level[first] + level[first + 1] + level[first + size * 2] + level[first + size * 2 + 1]) / 4.0
            }).collect::<Vec<_>>();
            all.extend(level.iter().flat_map(|c| [screen(c.x), screen(c.y), screen(c.z), (c.w * 255.0).round() as u8]));
        }
        all
    }).collect();
    let descriptor = TextureDescriptor {
        label: Some("block pictures"), size: Extent3d { width: wide as u32, height: wide as u32, depth_or_array_layers: layers.len() as u32 }, mip_level_count: levels, sample_count: 1,
        dimension: TextureDimension::D2, format: TextureFormat::Rgba8UnormSrgb, usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST, view_formats: &[],
    };
    device.create_texture_with_data(queue, &descriptor, util::TextureDataOrder::LayerMajor, &layers.concat()).create_view(&TextureViewDescriptor { dimension: Some(TextureViewDimension::D2Array), ..Default::default() })
}

fn light(value: u8) -> f32 {
    let c = value as f32 / 255.0;
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

fn screen(value: f32) -> u8 { ((if value <= 0.0031308 { value * 12.92 } else { 1.055 * value.powf(1.0 / 2.4) - 0.055 }) * 255.0).round() as u8 }

/// The triangles of the box. Each side has its own corners, so the edges are hard.
fn box_model() -> (Vec<[f32; 6]>, Vec<u16>) {
    let (mut points, mut order) = (vec![], vec![]);
    for axis in 0..3 {
        for sign in [1.0, -1.0] {
            let (mut normal, mut across) = (Vec3::ZERO, Vec3::ZERO);
            normal[axis] = sign;
            across[(axis + 1) % 3] = 1.0;
            let (up, first) = (normal.cross(across), points.len() as u16);
            for (u, v) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                let p = normal + across * u + up * v;
                points.push([p.x, p.y, p.z, normal.x, normal.y, normal.z]);
            }
            order.extend([0, 1, 2, 2, 1, 3].map(|i| first + i));
        }
    }
    (points, order)
}

/// The planes that limit the visible space.
fn planes(m: Mat4) -> [Vec4; 4] {
    let r = |i| m.row(i);
    [r(3) + r(0), r(3) - r(0), r(3) + r(1), r(3) - r(1)]
}

fn is_visible(low: Vec3, high: Vec3, planes: &[Vec4]) -> bool {
    planes.iter().all(|p| Vec3::select(p.truncate().cmpgt(Vec3::ZERO), high, low).dot(p.truncate()) + p.w >= 0.0)
}

fn shadow_matrix(camera: &Camera, sun: Vec3) -> Mat4 {
    let right = Vec3::Z.cross(sun).normalize();
    let (up, radius, depth) = (sun.cross(right), SHADOW_RADIUS, 260.0);
    // The map moves in full pixels, so the shadow edges stay still when the camera moves.
    let texel = 2.0 * radius as f64 / SHADOW_SIZE as f64;
    let snap = |axis: Vec3| {
        let position = axis.as_dvec3().dot(camera.position);
        (position - (position / texel).floor() * texel) as f32
    };
    let ahead = camera.forward().with_y(0.0) * radius * 0.45;
    let part = |axis: Vec3| (axis.dot(ahead) / texel as f32).round() * texel as f32;
    rows([(right / radius).extend((snap(right) - part(right)) / radius), (up / radius).extend((snap(up) - part(up)) / radius), (-sun / (2.0 * depth)).extend(0.5), Vec4::W])
}
