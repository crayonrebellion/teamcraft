//! The list of waypoints next to the map, the page for one waypoint, and the direction to the waypoint that the player follows.

use super::*;
use egui::{Align2, Painter, Sense, Stroke, Ui, pos2, vec2};
use glam::DVec2;
use teamcraft_net::{Offers, Waypoint};

pub const WIDTH: f32 = 256.0;

const COLORS: [u32; Waypoint::COLOR_COUNT as usize] = [0xD9534F, 0xE08A2E, 0xC9A227, 0x4E9F50, 0x2F9C95, 0x3F7FD0, 0x8A5CC7, 0xD0609B];

/// The symbols have nine rows with nine points.
const SYMBOLS: [(&str, [&str; 9]); Waypoint::SYMBOL_COUNT as usize] = [
    ("Flag", [".##......", ".#####...", ".#######.", ".#####...", ".##......", ".##......", ".##......", ".##......", ".##......"]),
    ("House", ["....#....", "...###...", "..#####..", ".#######.", "#########", ".#######.", ".##...##.", ".##...##.", ".##...##."]),
    ("Mine", ["..#####..", ".#######.", "##..#..##", "#...#...#", "....#....", "....#....", "....#....", "....#....", "....#...."]),
    ("Dragon", ["#.......#", "##.....##", ".##...##.", ".#######.", "##.###.##", "#########", ".#######.", ".#.###.#.", "..#####.."]),
    ("Star", ["....#....", "....#....", "...###...", "#########", ".#######.", "..#####..", "..#####..", ".###.###.", ".#.....#."]),
    ("Tree", ["...###...", "..#####..", ".#######.", "#########", "#########", ".###.###.", "....#....", "....#....", "...###..."]),
    ("Water", ["....#....", "....#....", "...###...", "..#####..", ".#######.", ".#######.", ".#######.", "..#####..", "........."]),
    ("Heart", [".........", ".##...##.", "####.####", "#########", "#########", ".#######.", "..#####..", "...###...", "....#...."]),
    ("Chest", [".........", ".#######.", "#########", "#########", ".........", "####.####", "###...###", "####.####", "#########"]),
    ("Paw", ["..#...#..", "..#...#..", "#.......#", "#..###..#", "..#####..", ".#######.", ".#######.", "..##.##..", "........."]),
];

/// Draws the symbol on a square with the color of the waypoint.
pub fn symbol(painter: &Painter, center: Pos2, size: f32, waypoint: &Waypoint, opacity: f32) {
    let rect = Rect::from_center_size(center, Vec2::splat(size));
    painter.rect(rect, 0.0, hex(COLORS[waypoint.color as usize % COLORS.len()]).gamma_multiply(opacity), Stroke::new(1.5, Color32::WHITE.gamma_multiply(opacity)), egui::StrokeKind::Outside);
    let (point, corner) = (size * 0.78 / 9.0, center - Vec2::splat(size * 0.39));
    for (y, row) in SYMBOLS[waypoint.symbol as usize % SYMBOLS.len()].1.iter().enumerate() {
        // One rectangle holds all points that follow each other in a row.
        let mut x = 0;
        for run in row.split_inclusive('.') {
            let count = run.trim_end_matches('.').len();
            if count > 0 { painter.rect_filled(Rect::from_min_size(corner + vec2(x as f32, y as f32) * point, vec2(count as f32, 1.0) * point), 0.0, Color32::WHITE.gamma_multiply(opacity)); }
            x += run.len();
        }
    }
}

pub fn place(waypoint: &Waypoint) -> DVec2 { DVec2::new(waypoint.position.x as f64 + 0.5, waypoint.position.z as f64 + 0.5) }

/// The waypoints of the area in which the player is. The Underglow has its own waypoints.
pub fn is_here(session: &Session, waypoint: &Waypoint) -> bool { underglow::contains_x(waypoint.position.x as f64) == underglow::contains_x(session.body.position.x) }

fn distance(session: &Session, waypoint: &Waypoint) -> f64 { place(waypoint).distance(DVec2::new(session.body.position.x, session.body.position.z)) }

/// The page for one waypoint. The number of a new waypoint is zero.
pub struct Page { pub waypoint: Waypoint, wants_focus: bool, asks_delete: bool }

impl Page {
    pub fn new(waypoint: Waypoint) -> Self { Self { wants_focus: waypoint.number == 0, waypoint, asks_delete: false } }

    /// A new private waypoint with the next color.
    pub fn mark(session: &Session, position: BlockPosition) -> Self {
        let count = session.client.waypoints.len() as u8;
        Self::new(Waypoint { number: 0, owner: session.client.member, name: String::new(), color: count % Waypoint::COLOR_COUNT, symbol: 0, position, shared: Offers(vec![]) })
    }
}

/// Shows the list or the page. Returns the place that the map must show.
pub fn side(ui: &mut Ui, session: &mut Session, page: &mut Option<Page>, height: f32, closes: &mut bool) -> Option<DVec2> {
    ui.set_width(WIDTH);
    ui.set_height(height);
    ui.spacing_mut().item_spacing.y = 8.0;
    ui.horizontal(|ui| {
        ui.set_min_height(36.0);
        let title = page.as_ref().map_or("Waypoints", |p| if p.waypoint.number == 0 { "New waypoint" } else { "Waypoint" });
        strong(ui, title, 18.0, MIST);
        right(ui, |ui| *closes = close_button(ui));
    });
    match page {
        Some(open) => {
            let is_done = if open.waypoint.owner == session.client.member { edit(ui, session, open) } else { shared(ui, session, open) };
            if is_done { *page = None; }
            None
        }
        None => list(ui, session, page, height),
    }
}

fn list(ui: &mut Ui, session: &mut Session, page: &mut Option<Page>, height: f32) -> Option<DVec2> {
    if button(ui, "Mark this place", true).clicked() { *page = Some(Page::mark(session, BlockPosition::at(session.body.position))); }
    let mut waypoints: Vec<&Waypoint> = session.client.waypoints.iter().filter(|w| is_here(session, w)).collect();
    waypoints.sort_by(|a, b| distance(session, a).total_cmp(&distance(session, b)));
    if waypoints.is_empty() { text(ui, "Right-click a place on the map to give it a name. You can share it with your family.", 13.0); }
    let mut chosen = None;
    egui::ScrollArea::vertical().auto_shrink(false).max_height(height - 88.0).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 5.0;
        for waypoint in waypoints {
            let (rect, response) = ui.allocate_exact_size(vec2(WIDTH - 12.0, 42.0), Sense::click());
            let opacity = if session.hidden.contains(&waypoint.number) { 0.4 } else { 1.0 };
            ui.painter().rect_filled(rect, 3.0, MIST.gamma_multiply(if response.hovered() { 0.18 } else { 0.07 }));
            if session.followed == Some(waypoint.number) { outline(ui.painter(), rect, 1.5, AMBER); }
            symbol(ui.painter(), rect.min + vec2(22.0, 21.0), 24.0, waypoint, opacity);
            let name = egui::text::LayoutJob::simple_singleline(waypoint.name.clone(), bold(13.5), MIST.gamma_multiply(opacity));
            let galley = ui.painter().layout_job(egui::text::LayoutJob { wrap: egui::text::TextWrapping::truncate_at_width(WIDTH - 60.0), ..name });
            ui.painter().galley(rect.min + vec2(44.0, 5.0), galley, MIST);
            let count = waypoint.shared.0.len();
            let more = if waypoint.owner != session.client.member { format!(", from {}", owner(session, waypoint)) } else if count > 0 { format!(", shared with {count}") } else { String::new() };
            ui.painter().text(rect.min + vec2(44.0, 24.0), Align2::LEFT_TOP, format!("{:.0} blocks{more}", distance(session, waypoint)), plain(11.5), MIST.gamma_multiply(0.7 * opacity));
            response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("Waypoint {}", waypoint.name)));
            if response.clicked() { chosen = Some(waypoint.clone()); }
        }
    });
    chosen.map(|waypoint| {
        let place = place(&waypoint);
        *page = Some(Page::new(waypoint));
        place
    })
}

fn owner(session: &Session, waypoint: &Waypoint) -> String { session.client.members.get(waypoint.owner as usize).map_or("another player".into(), |m| m.name.clone()) }

fn follow(ui: &mut Ui, session: &mut Session, waypoint: &Waypoint) {
    let mut is_followed = session.followed == Some(waypoint.number);
    if toggle(ui, &mut is_followed, "Show me the direction", true) { session.follow(is_followed.then_some(waypoint.number)); }
}

/// The page for a waypoint of a different player.
fn shared(ui: &mut Ui, session: &mut Session, page: &Page) -> bool {
    let waypoint = &page.waypoint;
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::hover());
        symbol(ui.painter(), rect.center(), 30.0, waypoint, 1.0);
        ui.vertical(|ui| { strong(ui, &waypoint.name, 17.0, MIST); });
    });
    text(ui, format!("{} shared this waypoint with you.", owner(session, waypoint)), 13.0);
    note(ui, format!("It is {:.0} blocks from you.", distance(session, waypoint)));
    follow(ui, session, waypoint);
    let mut is_shown = !session.hidden.contains(&waypoint.number);
    if toggle(ui, &mut is_shown, "Show it on my map", true) { session.hide(waypoint.number, !is_shown); }
    button(ui, "Back", false).clicked() || !session.client.waypoints.iter().any(|w| w.number == waypoint.number)
}

/// The page on which the owner changes a waypoint. Returns true when the page is complete.
fn edit(ui: &mut Ui, session: &mut Session, page: &mut Page) -> bool {
    let waypoint = &mut page.waypoint;
    let is_new = waypoint.number == 0;
    let mut is_done = field(ui, &mut waypoint.name, "Name of the place", WIDTH, Waypoint::NAME_LIMIT, &mut page.wants_focus);
    let tile = |ui: &mut Ui, name: String, is_on: bool, waypoint: Waypoint| {
        let (rect, response) = ui.allocate_exact_size(Vec2::splat(27.0), Sense::click());
        symbol(ui.painter(), rect.center(), 21.0, &waypoint, if is_on || response.hovered() { 1.0 } else { 0.55 });
        if is_on { outline(ui.painter(), rect.expand(1.0), 2.0, AMBER); }
        response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, is_on, &name));
        response.clicked()
    };
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing = vec2(4.0, 5.0);
        ui.horizontal(|ui| for color in 0..Waypoint::COLOR_COUNT {
            if tile(ui, format!("Color {}", color + 1), waypoint.color == color, Waypoint { color, ..waypoint.clone() }) { waypoint.color = color; }
        });
        ui.horizontal_wrapped(|ui| for number in 0..Waypoint::SYMBOL_COUNT {
            if tile(ui, format!("Symbol {}", SYMBOLS[number as usize].0), waypoint.symbol == number, Waypoint { symbol: number, ..waypoint.clone() }) { waypoint.symbol = number; }
        });
    });
    strong(ui, "Share it with", 14.0, AMBER);
    let others: Vec<(u8, &teamcraft_net::Member)> = session.client.members.iter().enumerate().map(|(i, m)| (i as u8, m)).filter(|(i, _)| *i != session.client.member).collect();
    if others.is_empty() { note(ui, "Nobody else joined this world. You can share the waypoint later."); }
    egui::ScrollArea::vertical().auto_shrink([false, true]).max_height(140.0).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 4.0;
        if others.len() > 1 {
            let mut is_for_all = others.iter().all(|(i, _)| waypoint.shared.0.contains(i));
            if toggle(ui, &mut is_for_all, "The whole family", true) { waypoint.shared.0 = if is_for_all { others.iter().map(|(i, _)| *i).collect() } else { vec![] }; }
        }
        for (number, member) in others {
            let mut is_shared = waypoint.shared.0.contains(&number);
            if toggle(ui, &mut is_shared, &member.name, true) { if is_shared { waypoint.shared.0.push(number) } else { waypoint.shared.0.retain(|n| *n != number) } }
        }
    });
    if !is_new { follow(ui, session, waypoint); }
    ui.horizontal(|ui| {
        is_done |= named_button_if(ui, true, "Save", true, "Save Waypoint");
        if is_done { session.client.set_waypoint(waypoint.clone()); }
        if button(ui, "Cancel", false).clicked() { is_done = true; }
        if !is_new && button(ui, if page.asks_delete { "Yes, delete" } else { "Delete" }, false).clicked() {
            // The player clicks two times, because the waypoint does not come back.
            if page.asks_delete { session.client.remove_waypoint(waypoint.number); is_done = true; }
            page.asks_delete = true;
        }
    });
    is_done
}

/// The name, the direction, and the distance of the waypoint that the player follows.
pub fn direction(painter: &Painter, top: Pos2, session: &Session) {
    let Some(waypoint) = session.followed.and_then(|f| session.client.waypoints.iter().find(|w| w.number == f)) else { return };
    let (distance, height) = (distance(session, waypoint), waypoint.position.y as f64 - session.body.position.y);
    let is_here = is_here(session, waypoint);
    let info = if !is_here { if underglow::contains_x(waypoint.position.x as f64) { "In the Underglow".into() } else { "Below the open sky".into() } }
        else if distance < 12.0 && waypoint.position.y != Waypoint::NO_HEIGHT && height.abs() > 3.0 { format!("{:.0} blocks {} you", height.abs(), if height > 0.0 { "above" } else { "below" }) }
        else if distance < 4.0 { "You are here".into() }
        else { format!("{distance:.0} blocks") };
    let name = painter.layout_no_wrap(waypoint.name.clone(), bold(14.0), Color32::WHITE);
    let info = painter.layout_no_wrap(info, plain(12.5), MIST);
    let width = name.size().x.max(info.size().x) + 96.0;
    let rect = Rect::from_min_size(top - vec2(width / 2.0, 0.0), vec2(width, 46.0));
    painter.rect_filled(rect, 3.0, NIGHT.gamma_multiply(0.72));
    symbol(painter, rect.min + vec2(25.0, 23.0), 26.0, waypoint, 1.0);
    painter.galley(rect.min + vec2(48.0, 5.0), name, MIST);
    painter.galley(rect.min + vec2(48.0, 24.0), info, MIST);
    if !is_here || distance < 4.0 { return; }
    let offset = place(waypoint) - DVec2::new(session.body.position.x, session.body.position.z);
    let turn = offset.x.atan2(-offset.y) as f32 - session.yaw;
    let center = pos2(rect.max.x - 24.0, rect.center().y);
    let point = |x: f32, y: f32| center + vec2(x * turn.cos() - y * turn.sin(), x * turn.sin() + y * turn.cos());
    // The arrow has steps, because all parts of the game are blocks.
    for (x, y, w, h) in [(-2.0, -15.0, 4.0, 4.0), (-5.0, -12.0, 10.0, 4.0), (-8.0, -9.0, 16.0, 4.0), (-11.0, -6.0, 22.0, 4.0), (-4.0, -3.0, 8.0, 16.0)] {
        painter.add(egui::Shape::convex_polygon(vec![point(x, y), point(x + w, y), point(x + w, y + h), point(x, y + h)], AMBER, Stroke::NONE));
    }
}
