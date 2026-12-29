//! The settings of this computer. The list on the left side selects one topic, so each topic has much space.

use super::*;
use crate::settings::{self, Settings};
use egui::{Align, Align2, Grid, Layout, Sense, Stroke, StrokeKind, TextureHandle, Ui, UiBuilder, pos2, vec2};
use teamcraft_render::paint::Style;

const LIST_WIDTH: f32 = 176.0;
const PAGE_WIDTH: f32 = 584.0;
/// The height of each page. The page "Keys" is the longest, and the letters of some systems are taller than the letters of macOS.
const HEIGHT: f32 = 450.0;
const CARD: Vec2 = Vec2::new(184.0, 103.5);

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum Topic { #[default] Look, Screen, Sound, Mouse, Keys }

impl Topic {
    pub const ALL: [Topic; 5] = [Topic::Look, Topic::Screen, Topic::Sound, Topic::Mouse, Topic::Keys];

    pub fn name(self) -> &'static str { ["Look of the world", "Screen", "Sound", "Mouse and controller", "Keys"][self as usize] }
}

/// The condition of the settings panel.
#[derive(Default)]
pub struct Options {
    pub topic: Topic,
    /// The action that waits for a new key.
    pub waiting: Option<Action>,
    /// One small picture for each look.
    cards: Vec<TextureHandle>,
}

/// The same place in each look of the world.
const CARDS: [&[u8]; Style::ALL.len()] = [
    include_bytes!("../../assets/looks/original.png"), include_bytes!("../../assets/looks/storybook.png"), include_bytes!("../../assets/looks/ink.png"),
    include_bytes!("../../assets/looks/watercolor.png"), include_bytes!("../../assets/looks/pencils.png"),
];

fn load_cards(ctx: &Context) -> Vec<TextureHandle> {
    CARDS.iter().zip(Style::ALL).map(|(bytes, style)| {
        let picture = image::load_from_memory(bytes).expect("The app has this picture.").into_rgba8();
        let size = [picture.width() as usize, picture.height() as usize];
        ctx.load_texture(format!("look {}", style.name()), egui::ColorImage::from_rgba_unmultiplied(size, &picture), egui::TextureOptions::LINEAR)
    }).collect()
}

/// Shows the settings. Returns true when the player closes the panel.
pub fn show(ctx: &Context, options: &mut Options) -> bool {
    let closes = dialog(ctx, "settings", |ui| {
        ui.set_width(LIST_WIDTH + PAGE_WIDTH + 40.0);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.vertical(|ui| {
                ui.set_width(LIST_WIDTH);
                ui.spacing_mut().item_spacing.y = 6.0;
                strong(ui, "Settings", 23.0, MIST);
                ui.add_space(8.0);
                for topic in Topic::ALL {
                    if wide_button(ui, topic.name(), if options.topic == topic { Tone::Main } else { Tone::Quiet }) { (options.topic, options.waiting) = (topic, None); }
                }
            });
            ui.add_space(20.0);
            let line = ui.cursor().min;
            ui.painter().vline(line.x, line.y..=line.y + HEIGHT, Stroke::new(1.0, MIST.gamma_multiply(0.14)));
            ui.add_space(20.0);
            // The page has a fixed place, so the panel keeps its size when the player selects a different topic.
            let place = ui.allocate_exact_size(vec2(PAGE_WIDTH, HEIGHT), Sense::hover()).0;
            let ui = &mut ui.new_child(UiBuilder::new().max_rect(place).layout(Layout::top_down(Align::Min)));
            settings::change(|s| match options.topic {
                Topic::Look => look(ui, s, &mut options.cards),
                Topic::Screen => screen(ui, s),
                Topic::Sound => sound(ui, s),
                Topic::Mouse => mouse(ui, s),
                Topic::Keys => keys(ui, s, &mut options.waiting),
            });
        });
        ui.add_space(6.0);
        panels::right_row(ui, |ui| button(ui, "Done", true).clicked())
    });
    if closes { options.waiting = None; }
    closes
}

/// The title of a topic, with one sentence about it.
fn head(ui: &mut Ui, title: &str, about: &str) {
    strong(ui, title, 18.0, MIST);
    note(ui, about);
    ui.add_space(6.0);
}

fn look(ui: &mut Ui, s: &mut Settings, cards: &mut Vec<TextureHandle>) {
    head(ui, "Look of the world", "Each player selects their own look. The other players do not see your selection.");
    if cards.is_empty() { *cards = load_cards(ui.ctx()); }
    ui.spacing_mut().item_spacing = vec2((PAGE_WIDTH - 3.0 * CARD.x) / 2.0, 14.0);
    for row in Style::ALL.chunks(3) {
        ui.horizontal(|ui| for style in row { if card(ui, &cards[*style as usize], style.name(), s.style() == *style) { s.look = *style as usize; } });
    }
    note(ui, "On a slow computer, select Original. Color pencils needs the most work from the graphics card.");
}

/// A picture with a name below it. Returns true after a click.
fn card(ui: &mut Ui, picture: &TextureHandle, name: &str, is_on: bool) -> bool {
    let (rect, response) = ui.allocate_exact_size(CARD + vec2(0.0, 30.0), Sense::click());
    ui.painter().rect_filled(rect, 3.0, if is_on { AMBER } else { MIST.gamma_multiply(if response.hovered() { 0.24 } else { 0.11 }) });
    ui.painter().image(picture.id(), Rect::from_min_size(rect.min, CARD), WHOLE, Color32::WHITE);
    ui.painter().text(pos2(rect.center().x, rect.max.y - 15.0), Align2::CENTER_CENTER, name, bold(13.5), if is_on { NIGHT } else { MIST });
    if is_on { ui.painter().rect_stroke(rect, 3.0, Stroke::new(3.0, AMBER), StrokeKind::Inside); }
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, ui.is_enabled(), is_on, name));
    response.clicked()
}

fn screen(ui: &mut Ui, s: &mut Settings) {
    head(ui, "Screen", "These settings are for this computer only.");
    let mut columns = s.view_columns as f64;
    amount(ui, "View distance", format!("{} blocks", s.view_columns * 32), "A smaller distance makes the game faster on a slow computer.", &mut columns, (4.0, 8.0), Some(1.0));
    s.view_columns = columns as i32;
    switch(ui, "Full screen", "The game uses the complete screen.", &mut s.is_full_screen);
    switch(ui, "Guide for new players", "A card in the corner tells you what you can do next.", &mut s.shows_guide);
}

fn sound(ui: &mut Ui, s: &mut Settings) {
    head(ui, "Sound", "Move a slider fully to the left for silence.");
    for (name, about, value) in [("Sounds", "Steps, tools, animals, and rain.", &mut s.sound_volume), ("Music", "The quiet songs of the day, the night, and the caves.", &mut s.music_volume)] {
        amount(ui, name, format!("{:.0} percent", *value * 100.0), about, value, (0.0, 1.0), None);
    }
}

fn mouse(ui: &mut Ui, s: &mut Settings) {
    head(ui, "Mouse and controller", "The speed is for the mouse. The game finds a controller when you connect it.");
    amount(ui, "Mouse speed", format!("{:.0} percent", s.look_speed * 100.0), "A higher speed turns your view faster.", &mut s.look_speed, (0.3, 2.5), None);
    switch(ui, "Reverse up and down", "Move the mouse up to look down.", &mut s.is_look_reversed);
    ui.add_space(4.0);
    strong(ui, "Controller", 14.0, AMBER);
    table(ui, "controller", 2, &[
        ("Left stick", "Move"), ("Right stick", "Look around"), ("Right trigger", "Dig or attack"), ("Left trigger", "Build or use"), ("A", "Jump or rise"), ("B", "Sneak or sink"),
        ("X", "Satchel or blocks"), ("Y", "Map"), ("Bumpers", "Select an item"), ("Left stick, press", "Run"), ("Down arrow", "Drop one item"), ("Menu button", "Rest stop"),
    ]);
    note(ui, "In a panel, the left stick moves the pointer, A clicks, and B closes the panel.");
}

fn keys(ui: &mut Ui, s: &mut Settings, waiting: &mut Option<Action>) {
    ui.horizontal(|ui| {
        strong(ui, "Keys", 18.0, MIST);
        right(ui, |ui| if pill(ui, "Use the usual keys", false) { s.reset_keys(); *waiting = None; });
    });
    match waiting {
        Some(action) => colored(ui, format!("Press the new key for \"{}\". Press Escape to keep the old key.", action.name()), 12.0, AMBER),
        None => note(ui, "Click a key to change it."),
    };
    ui.add_space(2.0);
    let half = Action::ALL.len() / 2;
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing = vec2(24.0, 5.0);
        for row in 0..half {
            ui.horizontal(|ui| for action in [Action::ALL[row], Action::ALL[row + half]] { key_row(ui, s, action, waiting); });
        }
    });
    ui.add_space(4.0);
    strong(ui, "More controls", 14.0, AMBER);
    let (run, fly) = (format!("{} two times", s.key(Action::Forward)), format!("{} two times", s.key(Action::Jump)));
    table(ui, "more", 1, &[
        ("Left button", "Dig, attack, or use the breath of a dragon"), ("Right button", "Build, use, feed, ride, trade, or wear armor"), ("1 to 8, or the wheel", "Select an item in the bar"),
        (&run, "Run"), (&fly, "Fly in a creative world"), (s.key(Action::Sneak), "Get off an animal, or put the cat down"),
    ]);
}

/// The name of an action and its key.
fn key_row(ui: &mut Ui, s: &Settings, action: Action, waiting: &mut Option<Action>) {
    let (rect, response) = ui.allocate_exact_size(vec2((PAGE_WIDTH - 24.0) / 2.0, 28.0), Sense::click());
    let (is_waiting, painter) = (*waiting == Some(action), ui.painter());
    painter.text(rect.left_center(), Align2::LEFT_CENTER, action.name(), plain(14.0), MIST);
    let cap = Rect::from_min_max(pos2(rect.max.x - 116.0, rect.min.y), rect.max);
    painter.rect_filled(cap, 3.0, if is_waiting { AMBER.gamma_multiply(0.4) } else { MIST.gamma_multiply(if response.hovered() { 0.24 } else { 0.13 }) });
    if is_waiting { outline(painter, cap, 1.5, AMBER); }
    painter.text(cap.center(), Align2::CENTER_CENTER, if is_waiting { "Press a key" } else { s.key(action) }, bold(13.0), MIST);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("{}: {}", action.name(), s.key(action))));
    if response.clicked() { *waiting = if is_waiting { None } else { Some(action) }; }
}

/// Controls and their effects. Each row has one or two pairs.
fn table(ui: &mut Ui, name: &str, pairs: usize, rows: &[(&str, &str)]) {
    Grid::new(name).num_columns(pairs * 2).spacing(vec2(18.0, 4.0)).min_col_width(if pairs == 1 { 130.0 } else { 118.0 }).show(ui, |ui| for row in rows.chunks(pairs) {
        for (control, effect) in row {
            strong(ui, *control, 13.0, MIST);
            colored(ui, *effect, 13.0, MIST.gamma_multiply(0.8));
        }
        ui.end_row();
    });
}

/// A row with a name, a short explanation, and a switch.
pub fn switch(ui: &mut Ui, name: &str, about: &str, value: &mut bool) {
    row_frame().inner_margin(12).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 3.0;
        toggle(ui, value, name, true);
        note(ui, about);
    });
}

/// A row with a name, the present value, a slider, and a short explanation.
fn amount(ui: &mut Ui, name: &str, shown: String, about: &str, value: &mut f64, (low, high): (f64, f64), step: Option<f64>) {
    row_frame().inner_margin(12).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 5.0;
        ui.horizontal(|ui| {
            text(ui, name, 14.0);
            right(ui, |ui| strong(ui, shown, 14.0, AMBER));
        });
        slider(ui, value, low, high, step);
        note(ui, about);
    });
}
