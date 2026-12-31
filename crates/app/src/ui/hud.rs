//! The parts of the screen that a player sees during the game.

use super::*;
use crate::settings::{self, Action};
use egui::{Align2, Area, FontId, Frame, Id, Order, Painter, RichText, Stroke, StrokeKind, pos2, vec2};

/// Draws a text with a dark surface around it. Returns the height.
fn label(painter: &Painter, center_top: Pos2, text: String, font: FontId, color: Color32, padding: Vec2) -> f32 {
    let galley = painter.layout_no_wrap(text, font, color);
    let rect = Rect::from_min_size(pos2(center_top.x - galley.size().x / 2.0 - padding.x, center_top.y), galley.size() + padding * 2.0);
    painter.rect_filled(rect, 3.0, NIGHT.gamma_multiply(0.72));
    painter.galley(rect.min + padding, galley, color);
    rect.height()
}

pub fn show(ctx: &Context, session: &mut Session, panels: &mut Panels, pictures: &mut Pictures) {
    let (screen, painter) = (ctx.content_rect(), ctx.layer_painter(egui::LayerId::background()));
    for tag in &session.tags {
        let font = bold(if tag.is_pet { 12.0 } else { 14.0 });
        let galley = painter.layout_no_wrap(tag.name.clone(), font, Color32::WHITE);
        let center = pos2(screen.min.x + tag.place.x * screen.width(), screen.min.y + tag.place.y * screen.height());
        let rect = Rect::from_center_size(center, galley.size() + if tag.is_pet { vec2(14.0, 4.0) } else { vec2(20.0, 6.0) });
        painter.rect(rect, 3.0, NIGHT.gamma_multiply(0.65), Stroke::new(1.5, explorer(tag.color)), StrokeKind::Inside);
        painter.galley(center - galley.size() / 2.0, galley, Color32::WHITE);
    }
    if session.panel == Panel::None {
        // The mark in the center of the view.
        let mark = Rect::from_center_size(screen.center(), Vec2::splat(10.0));
        outline(&painter, mark.expand(1.0), 4.0, Color32::from_black_alpha(90));
        outline(&painter, mark, 2.0, Color32::WHITE.gamma_multiply(0.9));
        if session.is_controlling() && let Some(target) = &session.target { show_target(&painter, screen.center() + vec2(0.0, 34.0), target); }
    }
    guide(ctx, session);
    let below = status(&painter, screen, session);
    wish(&painter, screen, below, session, pictures);
    let strength = session.warden_strength();
    if let Some(strength) = strength { warden(&painter, pos2(screen.center().x, 20.0), strength.0, strength.1); }
    waypoints::direction(&painter, pos2(screen.center().x, if strength.is_some() { 74.0 } else { 20.0 }), session);
    let top = bar(&painter, screen, session, pictures);
    chat(ctx, session, panels, screen.max.y - top + 8.0);
}

fn show_target(painter: &Painter, top: Pos2, target: &crate::session::Target) {
    let name = painter.layout_no_wrap(target.name.clone(), bold(14.0), if target.health.is_none() { AMBER } else { Color32::WHITE });
    let detail = target.detail.as_ref().map(|text| painter.layout_no_wrap(text.clone(), plain(12.0), MIST));
    let width = name.size().x.max(detail.as_ref().map_or(0.0, |d| d.size().x)).max(if target.health.is_some() { 130.0 } else { 0.0 });
    let height = name.size().y + detail.as_ref().map_or(0.0, |d| d.size().y + 3.0) + if target.health.is_some() { 12.0 } else { 0.0 };
    painter.rect_filled(Rect::from_min_size(top - vec2(width / 2.0 + 12.0, 0.0), vec2(width + 24.0, height + 12.0)), 3.0, NIGHT.gamma_multiply(0.72));
    let mut y = top.y + 6.0;
    for galley in [Some(name), detail].into_iter().flatten() {
        let size = galley.size();
        painter.galley(pos2(top.x - size.x / 2.0, y), galley, MIST);
        y += size.y + 3.0;
    }
    if let Some(health) = target.health { meter(painter, Rect::from_min_size(pos2(top.x - 65.0, y + 1.0), vec2(130.0, 8.0)), health, if health > 0.35 { GREEN } else { RED }); }
}

fn guide(ctx: &Context, session: &Session) {
    let Some((title, hint, part)) = &session.guide.shown else { return };
    Area::new(Id::unique("guide")).fixed_pos(pos2(20.0, 20.0)).order(Order::Background).interactable(false).show(ctx, |ui| {
        card_frame().inner_margin(12).show(ui, |ui| {
            ui.set_width(290.0);
            ui.spacing_mut().item_spacing.y = 5.0;
            ui.horizontal(|ui| {
                strong(ui, *title, 14.0, AMBER);
                right(ui, |ui| colored(ui, part, 12.0, MIST.gamma_multiply(0.65)));
            });
            text(ui, hint, 13.0);
        });
    });
}

/// The key for the map, the glimmer points, and the effects of the drinks.
fn status(painter: &Painter, screen: Rect, session: &Session) -> f32 {
    let mut y = screen.min.y + 20.0;
    // A card has two texts, or a small picture and one text.
    let mut card = |first: Option<(String, Color32)>, second: (String, FontId, Color32)| {
        let first = first.map(|(text, color)| painter.layout_no_wrap(text, bold(13.0), color));
        let second = painter.layout_no_wrap(second.0, second.1, second.2);
        let left = first.as_ref().map_or(15.0, |f| f.size().x);
        let rect = Rect::from_min_max(pos2(screen.max.x - 20.0 - left - second.size().x - 32.0, y), pos2(screen.max.x - 20.0, y + 30.0));
        painter.rect_filled(rect, 3.0, NIGHT.gamma_multiply(0.72));
        let place = |x: f32, height: f32| pos2(x, rect.center().y - height / 2.0);
        let end = rect.max.x - 12.0 - second.size().x;
        painter.galley(place(end, second.size().y), second, MIST);
        match first {
            Some(first) => { painter.galley(place(rect.min.x + 12.0, first.size().y), first, MIST); }
            None => diamond(painter, pos2(rect.min.x + 19.5, rect.center().y), 7.5, BLUE, Stroke::NONE),
        }
        y += 38.0;
    };
    card(Some((settings::key(Action::Map), AMBER)), ("Map".into(), plain(13.0), MIST));
    if session.client.is_creative { return y; }
    card(None, (session.client.glimmer.to_string(), bold(14.0), MIST));
    for (effect, seconds) in session.effects() { card(Some((effect.name().into(), MIST)), (format!("{}:{:02}", seconds / 60, seconds % 60), plain(13.0), MIST)); }
    y
}

/// The materials of the item that the player wants to make.
fn wish(painter: &Painter, screen: Rect, top: f32, session: &Session, pictures: &mut Pictures) {
    let Some(recipe) = session.wish.and_then(advice::recipe).filter(|_| !session.client.is_creative) else { return };
    let satchel = &session.client.satchel;
    let is_ready = satchel.can_make(recipe);
    let (width, line) = (214.0, 26.0);
    let rect = Rect::from_min_size(pos2(screen.max.x - 20.0 - width, top + 4.0), vec2(width, 42.0 + line * if is_ready { 1.0 } else { recipe.ingredients.len() as f32 }));
    painter.rect_filled(rect, 3.0, NIGHT.gamma_multiply(0.72));
    if is_ready { outline(painter, rect, 1.5, GREEN); }
    pictures.stack(painter, Rect::from_min_size(rect.min + vec2(7.0, 5.0), Vec2::splat(30.0)), &ItemStack::new(recipe.result.item, 1), 1.0);
    painter.text(pos2(rect.min.x + 44.0, rect.min.y + 20.0), Align2::LEFT_CENTER, recipe.result.item.name(), bold(14.0), if is_ready { GREEN } else { AMBER });
    let mut y = rect.min.y + 40.0 + line / 2.0 - 4.0;
    if is_ready {
        let place = recipe.station.block().map_or("Open your satchel to make it.".into(), |b| format!("Go to a {} to make it.", b.definition().name));
        painter.text(pos2(rect.min.x + 12.0, y), Align2::LEFT_CENTER, place, plain(12.5), MIST);
        return;
    }
    for part in &recipe.ingredients {
        let (has, needs) = (satchel.count_any(part), part.count as usize);
        pictures.stack(painter, Rect::from_center_size(pos2(rect.min.x + 22.0, y), Vec2::splat(22.0)), &ItemStack::new(part.options[0], 1), 1.0);
        painter.text(pos2(rect.min.x + 38.0, y), Align2::LEFT_CENTER, &part.name, plain(12.5), MIST);
        painter.text(pos2(rect.max.x - 10.0, y), Align2::RIGHT_CENTER, format!("{} of {needs}", has.min(needs)), bold(12.5), if has >= needs { GREEN } else { MISSING });
        y += line;
    }
}

/// A square that stands on one corner.
pub fn diamond(painter: &Painter, center: Pos2, radius: f32, color: Color32, stroke: Stroke) {
    let points = [vec2(0.0, -radius), vec2(radius, 0.0), vec2(0.0, radius), vec2(-radius, 0.0)].map(|p| center + p).to_vec();
    painter.add(egui::Shape::convex_polygon(points, color, stroke));
}

fn warden(painter: &Painter, top: Pos2, strength: f32, is_furious: bool) {
    for (offset, color) in [(1.5, Color32::BLACK), (0.0, Color32::WHITE)] { painter.text(top + Vec2::splat(offset), Align2::CENTER_TOP, if is_furious { "The angry Tide Warden" } else { "Tide Warden" }, bold(17.0), color); }
    let rect = Rect::from_min_size(top + vec2(-200.0, 26.0), vec2(400.0, 12.0));
    meter(painter, rect, strength, hex(if is_furious { 0xE0452E } else { 0x3FC9C4 }));
    outline(painter, rect, 1.5, MIST.gamma_multiply(0.5));
}

/// The small pictures of the meters: a heart, a leaf, and a bubble. Each letter is one square.
const HEART: [&str; 6] = [".##.##.", "#######", "#######", ".#####.", "..###..", "...#..."];
const LEAF: [&str; 6] = ["...###.", "..#####", ".######", ".#####.", ".####..", "#......"];
const BUBBLE: [&str; 6] = ["..###..", ".#...#.", "#..#..#", "#.....#", ".#...#.", "..###.."];

fn gauge(painter: &Painter, corner: Pos2, picture: &[&str; 6], part: f32, color: Color32) -> f32 {
    let color = if part < 0.25 { RED } else { color };
    let rect = Rect::from_min_size(corner, vec2(172.0, 27.0));
    painter.rect_filled(rect, 3.0, NIGHT.gamma_multiply(0.72));
    for (y, row) in picture.iter().enumerate() {
        for (x, _) in row.bytes().enumerate().filter(|(_, c)| *c == b'#') {
            painter.rect_filled(Rect::from_min_size(corner + vec2(11.0 + x as f32 * 2.0, 7.5 + y as f32 * 2.0), Vec2::splat(2.0)), 0.0, color);
        }
    }
    meter(painter, Rect::from_min_size(corner + vec2(33.0, 9.0), vec2(128.0, 9.0)), part, color);
    rect.width() + 10.0
}

/// The items in the hand of the player, the meters, and a hint. Returns the top of this area.
fn bar(painter: &Painter, screen: Rect, session: &Session, pictures: &mut Pictures) -> f32 {
    let (count, side, space) = (session.slots.len() as f32, 50.0, 6.0);
    let size = vec2(count * side + (count - 1.0) * space + 16.0, side + 16.0);
    let area = Rect::from_min_size(pos2(screen.center().x - size.x / 2.0, screen.max.y - 18.0 - size.y), size);
    painter.rect_filled(area, 3.0, NIGHT.gamma_multiply(0.72));
    for slot in 0..session.slots.len() {
        let is_selected = slot == session.client.selected_slot;
        let corner = area.min + vec2(8.0 + slot as f32 * (side + space), 8.0);
        let rect = Rect::from_min_size(corner, Vec2::splat(side)).expand(if is_selected { 2.5 } else { 0.0 });
        painter.rect_filled(rect, 3.0, if is_selected { AMBER.gamma_multiply(0.32) } else { Color32::WHITE.gamma_multiply(0.06) });
        if let Some(stack) = session.bar(slot) { pictures.stack(painter, rect, &stack, 1.0); }
        if is_selected { outline(painter, rect, 2.5, AMBER); }
    }
    let mut y = area.min.y - 24.0;
    if let Some(stack) = session.held() {
        for (offset, color) in [(1.0, Color32::from_black_alpha(190)), (0.0, Color32::WHITE)] { painter.text(pos2(area.center().x, y) + Vec2::splat(offset), Align2::CENTER_TOP, title(&stack), bold(14.0), color); }
    }
    let key = settings::key(Action::Sneak);
    let hint = match session.mount {
        Some(AnimalKind::Dragon) => Some(format!("Look where you want to fly. Left button: {}. Press {key} to leave the dragon", session.breath_name().unwrap_or("breath"))),
        Some(_) => Some(format!("Press {key} to leave the horse")),
        None if session.client.heads.contains_key(&session.client.number) => Some(format!("Press {key} to put the cat on the ground")),
        None => None,
    };
    if let Some(hint) = hint {
        y -= 34.0;
        label(painter, pos2(area.center().x, y), hint, bold(13.0), AMBER, vec2(12.0, 5.0));
    }
    if !session.client.is_creative {
        let vitals = &session.client.vitals;
        let has_air = vitals.air < Vitals::AIR_LIMIT - 0.2;
        y -= 35.0;
        let mut x = area.center().x - if has_air { 268.0 } else { 177.0 };
        x += gauge(painter, pos2(x, y), &HEART, vitals.health / Vitals::LIMIT, hex(0xF2A33A));
        x += gauge(painter, pos2(x, y), &LEAF, vitals.energy / Vitals::LIMIT, GREEN);
        if has_air { gauge(painter, pos2(x, y), &BUBBLE, vitals.air / Vitals::AIR_LIMIT, hex(0x6CC5E0)); }
    }
    y
}

fn chat(ctx: &Context, session: &mut Session, panels: &mut Panels, bottom: f32) {
    let is_open = session.panel == Panel::Chat;
    if !is_open && session.chat_lines().next().is_none() { return; }
    let mut message = None;
    Area::new(Id::unique("chat")).anchor(Align2::LEFT_BOTTOM, vec2(20.0, -bottom)).order(if is_open { Order::Middle } else { Order::Background }).interactable(is_open).fade_in(false).show(ctx, |ui| {
        ui.set_width(390.0);
        ui.spacing_mut().item_spacing.y = 5.0;
        for line in session.chat_lines() {
            card_frame().show(ui, |ui| {
                let mut job = egui::text::LayoutJob::default();
                if let Some(name) = &line.name { job.append(&format!("{name}  "), 0.0, egui::TextFormat::simple(bold(14.0), AMBER)); }
                job.append(&line.text, 0.0, egui::TextFormat::simple(plain(14.0), Color32::WHITE));
                ui.label(job);
            });
        }
        if is_open {
            Frame::new().fill(NIGHT).corner_radius(3).show(ui, |ui| {
                if field(ui, &mut panels.text, "Write a message", 380.0, 200, &mut panels.wants_focus) { message = Some(std::mem::take(&mut panels.text)); }
            });
        }
    });
    if let Some(message) = message { session.say(&message); }
}

pub fn loading(ctx: &Context, part: f32) {
    panel(ctx, "loading", |ui| {
        ui.vertical_centered(|ui| {
            ui.set_width(240.0);
            strong(ui, "The world wakes up", 18.0, MIST);
            let (rect, _) = ui.allocate_exact_size(vec2(240.0, 8.0), egui::Sense::hover());
            meter(ui.painter(), rect, part / 0.6, AMBER);
        });
    });
    ctx.request_repaint();
}

pub fn problem(ctx: &Context, problem: &str) {
    Area::new(Id::unique("problem")).anchor(Align2::CENTER_TOP, vec2(0.0, 20.0)).order(Order::Foreground).show(ctx, |ui| {
        Frame::new().fill(RED.gamma_multiply(0.9)).inner_margin(12).corner_radius(3).show(ui, |ui| ui.label(RichText::new(format!("The world did not save: {problem}")).font(bold(14.0)).color(Color32::WHITE)));
    });
}
