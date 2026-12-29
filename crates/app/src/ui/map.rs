//! The map of the areas that the player saw.

use super::*;
use crate::map::{Marker, MarkerKind, WorldMap};
use egui::{Align2, Color32, ColorImage, Painter, Stroke, StrokeKind, TextureHandle, TextureOptions, vec2};
use glam::DVec2;

const WIDTH: usize = 720;
const HEIGHT: usize = 400;

pub struct MapView { scale: f64, shift: DVec2, picture: Option<TextureHandle>, drawn: Option<(u32, f64, i32, i32)>, page: Option<waypoints::Page> }

impl Default for MapView { fn default() -> Self { Self { scale: 2.0, shift: DVec2::ZERO, picture: None, drawn: None, page: None } } }

impl MapView { pub fn open(&mut self, waypoint: teamcraft_net::Waypoint) { self.page = Some(waypoints::Page::new(waypoint)); } }

/// Draws the visible part of the map. Each point of the picture has the color of one block.
fn draw(map: &WorldMap, corner: DVec2, scale: f64) -> ColorImage {
    let mut picture = ColorImage::filled([WIDTH, HEIGHT], hex(0x0B1A20));
    let columns: Vec<i32> = (0..WIDTH).map(|x| (corner.x + (x as f64 + 0.5) / scale).floor() as i32).collect();
    for y in 0..HEIGHT {
        let z = (corner.y + (y as f64 + 0.5) / scale).floor() as i32;
        let mut known = (i32::MAX, None);
        for (point, x) in picture.pixels_mut()[y * WIDTH..][..WIDTH].iter_mut().zip(&columns) {
            if known.0 != x >> 5 { known = (x >> 5, map.pixels.get(&ColumnPosition::new(x >> 5, z >> 5))); }
            if let Some(colors) = known.1 {
                let c = colors[(x & 31) as usize + (z & 31) as usize * 32];
                *point = Color32::from_rgb(c[0], c[1], c[2]);
            }
        }
    }
    picture
}

pub fn show(ctx: &Context, session: &mut Session, panels: &mut Panels) {
    let view = &mut panels.map;
    let mut closes = false;
    panel(ctx, "map", |ui| {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 18.0;
            ui.vertical(|ui| {
                ui.set_width(WIDTH as f32);
                ui.spacing_mut().item_spacing.x = 8.0;
                area(ui, session, view);
            });
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                if let (Some(place), Some(me)) = (waypoints::side(ui, session, &mut view.page, HEIGHT as f32 + 60.0, &mut closes), session.map.markers.last()) { view.shift = me.place - place; }
            });
        });
    });
    if closes { session.close_panel(); }
}

/// The picture of the areas, with all markers.
fn area(ui: &mut egui::Ui, session: &Session, view: &mut MapView) {
    let ctx = ui.ctx().clone();
    ui.horizontal(|ui| {
        strong(ui, if underglow::contains_x(session.body.position.x) { "Map of the Underglow" } else { "Map" }, 23.0, MIST);
        right(ui, |ui| {
            if button(ui, "Find Me", false).clicked() { view.shift = DVec2::ZERO; }
            if button(ui, "+", false).clicked() { view.scale = (view.scale * 2.0).min(8.0); }
            if button(ui, "\u{2212}", false).clicked() { view.scale = (view.scale / 2.0).max(0.5); }
        });
    });
    ui.add_space(4.0);
    let (rect, response) = ui.allocate_exact_size(vec2(WIDTH as f32, HEIGHT as f32), egui::Sense::click_and_drag());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, "Map picture"));
    let move_ = response.drag_delta();
    view.shift += DVec2::new(move_.x as f64, move_.y as f64) / view.scale;
    let map = &session.map;
    let Some(me) = map.markers.last() else { return };
    // The corner of the picture stays on the points of the screen, so the map does not shake.
    let corner = ((me.place - view.shift) * view.scale - DVec2::new(WIDTH as f64, HEIGHT as f64) / 2.0).round();
    let wanted = (map.version, view.scale, corner.x as i32, corner.y as i32);
    if view.drawn != Some(wanted) {
        let picture = draw(map, corner / view.scale, view.scale);
        match &mut view.picture { Some(old) => old.set(picture, TextureOptions::NEAREST), None => view.picture = Some(ctx.load_texture("map", picture, TextureOptions::NEAREST)) }
        view.drawn = Some(wanted);
    }
    if let Some(picture) = &view.picture { ui.painter().image(picture.id(), rect, WHOLE, Color32::WHITE); }
    let painter = ui.painter_at(rect);
    let point = |place: DVec2| {
        let place = place * view.scale - corner;
        rect.min + vec2(place.x as f32, place.y as f32)
    };
    let (own, others) = map.markers.split_last().expect("The player has a marker.");
    for marker in others { show_marker(&painter, rect, marker, me.place, point(marker.place)); }
    // The present page can change the look of its waypoint, or show a new one.
    let open = view.page.as_ref().map(|p| &p.waypoint);
    let shown = session.client.waypoints.iter().filter(|w| waypoints::is_here(session, w) && !session.hidden.contains(&w.number) && open.is_none_or(|o| o.number != w.number)).chain(open);
    let mut nearest: Option<(f32, &teamcraft_net::Waypoint)> = None;
    for waypoint in shown {
        let wanted = point(waypoints::place(waypoint));
        let place = Pos2::new(wanted.x.clamp(rect.min.x + 14.0, rect.max.x - 14.0), wanted.y.clamp(rect.min.y + 14.0, rect.max.y - 28.0));
        waypoints::symbol(&painter, place, 20.0, waypoint, 1.0);
        let is_outside = !rect.shrink(12.0).contains(wanted);
        let name = if waypoint.name.is_empty() { "New waypoint" } else { &waypoint.name };
        name_plate(&painter, rect, if is_outside { format!("{name}, {:.0} blocks", waypoints::place(waypoint).distance(me.place)) } else { name.into() }, place.x, place.y + 21.0);
        if let Some(pointer) = response.interact_pointer_pos() {
            let distance = pointer.distance(place);
            if distance < 16.0 && nearest.is_none_or(|n| distance < n.0) { nearest = Some((distance, waypoint)); }
        }
    }
    show_marker(&painter, rect, own, me.place, point(own.place));
    let clicked = nearest.map(|n| n.1.clone());
    if response.clicked() && let Some(waypoint) = &clicked && waypoint.number != 0 { view.page = Some(waypoints::Page::new(waypoint.clone())); }
    if response.secondary_clicked() && let Some(pointer) = response.interact_pointer_pos() {
        let place = (DVec2::new((pointer.x - rect.min.x) as f64, (pointer.y - rect.min.y) as f64) + corner) / view.scale;
        let position = BlockPosition::new(cell(place.x), teamcraft_net::Waypoint::NO_HEIGHT, cell(place.y));
        // A place in the other area is too far to be on this map.
        if underglow::contains_x(place.x) == underglow::contains_x(session.body.position.x) { view.page = Some(waypoints::Page::mark(session, position)); }
    }
    note(ui, "Drag the map to move it. Right-click a place to make a waypoint. North is at the top.");
}

/// A name on a dark surface. It stays in the area of the map.
fn name_plate(painter: &Painter, area: Rect, name: String, x: f32, y: f32) {
    let galley = painter.layout_no_wrap(name, bold(12.0), Color32::WHITE);
    let half = galley.size().x / 2.0 + 6.0;
    let center = Pos2::new(x.clamp(area.min.x + half, area.max.x - half), y);
    painter.rect_filled(Rect::from_center_size(center, galley.size() + vec2(8.0, 2.0)), 0.0, NIGHT.gamma_multiply(0.75));
    painter.galley(Align2::CENTER_CENTER.anchor_size(center, galley.size()).min, galley, Color32::WHITE);
}

fn show_marker(painter: &Painter, area: Rect, marker: &Marker, me: DVec2, wanted: Pos2) {
    // A marker outside the map stays at the edge, so it shows the direction.
    let place = Pos2::new(wanted.x.clamp(area.min.x + 16.0, area.max.x - 16.0), wanted.y.clamp(area.min.y + 16.0, area.max.y - 26.0));
    let is_outside = !area.shrink(14.0).contains(wanted);
    let white = Stroke::new(2.0, Color32::WHITE);
    let square = |x: f32, y: f32, w: f32, h: f32, color: Color32| { painter.rect_filled(Rect::from_min_size(place + vec2(x, y), vec2(w, h)), 0.0, color); };
    match marker.kind {
        MarkerKind::Me(yaw) => {
            let turn = |x: f32, y: f32| place + vec2(x * yaw.cos() - y * yaw.sin(), x * yaw.sin() + y * yaw.cos());
            painter.add(egui::Shape::convex_polygon(vec![turn(-3.0, -13.0), turn(3.0, -13.0), turn(3.0, -5.0), turn(-3.0, -5.0)], Color32::WHITE, Stroke::NONE));
            painter.add(egui::Shape::convex_polygon(vec![turn(-6.0, -6.0), turn(6.0, -6.0), turn(6.0, 6.0), turn(-6.0, 6.0)], explorer(marker.color), white));
        }
        MarkerKind::Player => { painter.rect(Rect::from_center_size(place, Vec2::splat(12.0)), 0.0, explorer(marker.color), white, StrokeKind::Middle); }
        MarkerKind::Well => hud::diamond(painter, place, 8.5, hex(0x56E0CF), white),
        MarkerKind::Bell => hud::diamond(painter, place, 8.5, hex(0xF7D88C), white),
        MarkerKind::Village => {
            // A small house: a wall and a roof with two steps.
            for (x, y, w, h, color) in [
                (-9.0, -4.0, 18.0, 5.0, 0xFFFFFF), (-5.0, -9.0, 10.0, 5.0, 0xFFFFFF), (-7.0, 1.0, 14.0, 9.0, 0xFFFFFF),
                (-7.0, -3.0, 14.0, 4.0, 0xC8623F), (-3.0, -7.0, 6.0, 4.0, 0xC8623F), (-5.0, 2.0, 10.0, 6.0, 0xE8B25C),
            ] { square(x, y, w, h, hex(color)); }
        }
    }
    let shows_distance = is_outside || matches!(marker.kind, MarkerKind::Well | MarkerKind::Bell | MarkerKind::Village);
    let name = if shows_distance { format!("{}, {:.0} blocks", marker.name, marker.place.distance(me)) } else { marker.name.clone() };
    // The label of a village is above it, so a player in the village does not cover it.
    let y = place.y + if marker.kind == MarkerKind::Village && place.y > area.min.y + 30.0 { -20.0 } else { 17.0 };
    name_plate(painter, area, name, place.x, y);
}
