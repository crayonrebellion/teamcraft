//! The menus and the panels. All parts are flat rectangles, so they agree with the world of blocks.

mod blocks;
mod crafting;
pub mod hud;
mod map;
pub mod menu;
pub mod options;
mod panels;
mod satchel;
mod style;
mod waypoints;

use crate::session::{Panel, Session};
use crate::settings::Action;
use egui::{Color32, Context, Pos2, Rect, TextureId, Vec2};
use glimmer_core::*;
use glimmer_net::ItemPlace;
use glimmer_render::icon::{ICON_SIZE, icon};
use std::collections::HashMap;
use std::sync::mpsc::{Receiver, channel};
pub use style::*;

/// The pictures of all items. A different thread makes them, so the panels open quickly.
pub struct Pictures { made: Receiver<(Item, Vec<u8>)>, waiting: HashMap<Item, Vec<u8>>, textures: HashMap<Item, egui::TextureHandle> }

impl Default for Pictures {
    fn default() -> Self {
        let (sender, made) = channel();
        std::thread::spawn(move || {
            let blocks = BlockKind::ALL.iter().filter(|k| k.definition().is_breakable()).map(|k| Item::block(*k));
            for item in Thing::ALL.iter().map(|t| Item::thing(*t)).chain(blocks) { if sender.send((item, icon(item))).is_err() { return; } }
        });
        Self { made, waiting: HashMap::new(), textures: HashMap::new() }
    }
}

impl Pictures {
    pub fn get(&mut self, ctx: &Context, item: Item) -> TextureId {
        self.waiting.extend(self.made.try_iter());
        let waiting = &mut self.waiting;
        self.textures.entry(item).or_insert_with(|| {
            let bytes = waiting.remove(&item).unwrap_or_else(|| icon(item));
            ctx.load_texture(format!("item {}", item.raw()), egui::ColorImage::from_rgba_premultiplied([ICON_SIZE; 2], &bytes), egui::TextureOptions::LINEAR)
        }).id()
    }

    /// Draws an item with its quantity and the condition of the tool.
    pub fn stack(&mut self, painter: &egui::Painter, rect: Rect, stack: &ItemStack, opacity: f32) {
        let picture = self.get(painter.ctx(), stack.item);
        painter.image(picture, rect.shrink(rect.width() * 0.1), WHOLE, Color32::WHITE.gamma_multiply(opacity));
        if stack.count > 1 {
            let place = rect.max - Vec2::new(3.0, 2.0);
            for (offset, color) in [(1.0, Color32::BLACK), (0.0, Color32::WHITE)] {
                painter.text(place + Vec2::splat(offset), egui::Align2::RIGHT_BOTTOM, stack.count, bold(14.0), color.gamma_multiply(opacity));
            }
        }
        if stack.durability() > 1 && stack.wear > 0 {
            let part = 1.0 - stack.wear as f32 / stack.durability() as f32;
            let bar = Rect::from_center_size(egui::pos2(rect.center().x, rect.max.y - 4.0), Vec2::new(rect.width() * 0.66, 3.0));
            meter(painter, bar, part, if part > 0.3 { Color32::from_rgb(0x6F, 0xAE, 0x9F) } else { RED });
        }
    }
}

/// The complete area of a texture.
pub const WHOLE: Rect = Rect { min: Pos2::ZERO, max: Pos2::new(1.0, 1.0) };

/// The rules that only the host can change.
#[derive(Clone, Copy, PartialEq)]
struct HostRules { is_peaceful: bool, hurts_players: bool, keeps_items: bool, is_guarded: bool }

/// The condition of the open panel. It starts again for each new panel, but the settings keep their topic.
#[derive(Default)]
pub struct Panels {
    /// Facts about the speed of the game for the pause panel.
    pub speed: Vec<String>,
    last: Option<Panel>,
    text: String,
    search: String,
    shows_only_possible: bool,
    /// The group of the crafting panel, or None for all items.
    group: Option<Group>,
    /// The item in the large panel, after the items that the player clicked before it.
    pages: Vec<Item>,
    /// The number of times that the player wants to make the item.
    amount: usize,
    /// The place that the player clicked first.
    source: Option<ItemPlace>,
    /// The item that the player moves with the mouse.
    drag: Option<(ItemPlace, ItemStack)>,
    /// The positions of all places in the panel.
    places: Vec<(ItemPlace, Rect)>,
    /// The place in the satchel of the tag that gets a name.
    tag_slot: Option<usize>,
    rune_slot: Option<usize>,
    wants_focus: bool,
    rules: Option<HostRules>,
    map: map::MapView,
    /// The item below the mouse pointer.
    hover: Option<(ItemStack, Pos2)>,
    pub options: options::Options,
}

impl Panels {
    /// Opens the page of a waypoint next to the map.
    pub fn show_waypoint(&mut self, waypoint: glimmer_net::Waypoint) { self.map.open(waypoint); }

    /// Shows the name of an item when the mouse pointer is on it.
    fn name(&mut self, response: &egui::Response, stack: Option<&ItemStack>) {
        if let (Some(stack), Some(place)) = (stack, response.hover_pos()) { self.hover = Some((stack.clone(), place)); }
    }
}

/// Shows all the parts of the screen that are on top of the world. Returns true when the player leaves the world.
pub fn game(ctx: &Context, session: &mut Session, panels: &mut Panels, pictures: &mut Pictures) -> bool {
    if panels.last != Some(session.panel) {
        *panels = Panels { last: Some(session.panel), wants_focus: true, options: std::mem::take(&mut panels.options), ..Default::default() };
        panels.options.waiting = None;
    }
    panels.hover = None;
    let mut leaves = false;
    let is_open = matches!(session.panel, Panel::None | Panel::Chat);
    if is_open { hud::show(ctx, session, panels, pictures); }
    if session.client.state == glimmer_net::ClientState::Connecting || session.ready_part < 0.6 { hud::loading(ctx, session.ready_part); }
    match session.panel {
        Panel::Pause => leaves = panels::pause(ctx, session, panels),
        Panel::Blocks => blocks::show(ctx, session, panels, pictures),
        Panel::Satchel => satchel::show(ctx, session, panels, pictures),
        Panel::Runes => panels::runes(ctx, session, panels, pictures),
        Panel::Map => map::show(ctx, session, panels),
        Panel::Trade => panels::trade(ctx, session, panels, pictures),
        Panel::PetName => panels::pet_name(ctx, session, panels),
        Panel::Settings => if options::show(ctx, &mut panels.options) { session.open(Panel::Pause); },
        Panel::None | Panel::Chat => {}
    }
    if session.client.faint_reason.is_some() { panels::faint(ctx, session); }
    if let Some(problem) = &session.save_problem { hud::problem(ctx, problem); }
    if let Some((stack, place)) = &panels.hover { hover_name(ctx, stack, *place); }
    leaves
}

/// The name of the item and of its rune.
pub fn title(stack: &ItemStack) -> String {
    let name = stack.item.name();
    if let Some(label) = stack.label() { return format!("{name}: {label}"); }
    stack.rune().map_or(name.clone(), |rune| format!("{name}, {} {}", rune.name(), stack.rune_level()))
}

/// The useful data of an item.
fn detail(stack: &ItemStack) -> Option<String> {
    let left = |durability: u16| format!("{} uses left", durability.saturating_sub(stack.wear));
    if let Some(tool) = stack.tool() { return Some(if tool.kind == ToolKind::Shears { left(tool.durability()) } else { format!("{:.1} damage, {}", tool.damage(), left(tool.durability())) }); }
    if let Some(armor) = stack.item.armor() { return Some(format!("Stops {:.0} percent of the damage, {}", armor.protection() * 100.0, left(armor.durability()))); }
    if let Some(level) = stack.item.pet_armor() { return Some(format!("For a wolf, cat, horse, or dragon. {:.1} times stronger", pet_armor::strength(level))); }
    let text = match stack.item.as_thing() {
        Some(Thing::NameTag) => if stack.label().is_none() { "Write a name on it at a workbench." } else { "Right-click your pet to give it this name." },
        Some(Thing::Leash) => "Right-click an animal to lead it. Right-click a fence to tie it there.",
        Some(Thing::Honeycomb) => "Food. It wakes up a pet without health, and two dragons with it have a baby.",
        _ => return stack.item.food().map(|food| format!("Food, {food:.0} energy")).or_else(|| stack.item.is_for_mouth().then(|| "Drink".into())),
    };
    Some(text.into())
}

fn hover_name(ctx: &Context, stack: &ItemStack, place: Pos2) {
    let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, egui::Id::unique("item name")));
    let name = painter.layout_no_wrap(title(stack), bold(14.0), Color32::WHITE);
    let detail = detail(stack).map(|text| painter.layout_no_wrap(text, plain(12.0), MIST.gamma_multiply(0.85)));
    let size = Vec2::new(name.size().x.max(detail.as_ref().map_or(0.0, |d| d.size().x)), name.size().y + detail.as_ref().map_or(0.0, |d| d.size().y + 1.0)) + Vec2::new(20.0, 10.0);
    let screen = ctx.content_rect();
    let corner = Pos2::new((place.x + 16.0).min(screen.max.x - size.x - 4.0), (place.y - size.y - 6.0).max(screen.min.y + 4.0));
    let rect = Rect::from_min_size(corner, size);
    painter.rect(rect, 3.0, Color32::from_rgb(0x0B, 0x14, 0x1B), egui::Stroke::new(1.5, AMBER), egui::StrokeKind::Inside);
    let line = name.size().y + 1.0;
    painter.galley(corner + Vec2::new(10.0, 5.0), name, Color32::WHITE);
    if let Some(detail) = detail { painter.galley(corner + Vec2::new(10.0, 5.0 + line), detail, MIST); }
}
