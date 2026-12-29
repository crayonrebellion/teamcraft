//! The colors, the letters, and the small square controls.

use egui::{Align2, Color32, Context, FontData, FontDefinitions, FontFamily, FontId, Frame, Id, Margin, Painter, Rect, Response, RichText, Sense, Stroke, StrokeKind, Ui, Vec2, pos2, vec2};
use teamcraft_render::figures::COLORS;
use std::sync::Arc;

pub const AMBER: Color32 = Color32::from_rgb(0xF2, 0xB0, 0x4A);
pub const NIGHT: Color32 = Color32::from_rgb(0x10, 0x23, 0x2B);
pub const MIST: Color32 = Color32::from_rgb(0xD7, 0xE8, 0xE6);
pub const RED: Color32 = Color32::from_rgb(0xE0, 0x60, 0x4C);
/// The color of the text for something that the player does not have.
pub const MISSING: Color32 = Color32::from_rgb(0xF0, 0x8A, 0x70);
pub const GREEN: Color32 = Color32::from_rgb(0x7D, 0xBB, 0x6A);
pub const BLUE: Color32 = Color32::from_rgb(0x9F, 0xC4, 0xFF);

pub fn hex(value: u32) -> Color32 { Color32::from_rgb((value >> 16) as u8, (value >> 8) as u8, value as u8) }
pub fn explorer(number: usize) -> Color32 { hex(COLORS[number % COLORS.len()]) }

pub fn plain(size: f32) -> FontId { FontId::proportional(size) }
pub fn bold(size: f32) -> FontId { FontId::new(size, FontFamily::Name("bold".into())) }

/// The fonts of the system that the game can use: the file, the number in the file, and true for a font with all weights.
const FONTS: [(&str, &str, u32, u32, bool); 6] = [
    ("/System/Library/Fonts/SFNS.ttf", "/System/Library/Fonts/SFNS.ttf", 0, 0, true),
    ("C:\\Windows\\Fonts\\segoeui.ttf", "C:\\Windows\\Fonts\\segoeuib.ttf", 0, 0, false),
    ("/usr/share/fonts/truetype/ubuntu/Ubuntu-R.ttf", "/usr/share/fonts/truetype/ubuntu/Ubuntu-B.ttf", 0, 0, false),
    ("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 0, 0, false),
    ("/usr/share/fonts/TTF/DejaVuSans.ttf", "/usr/share/fonts/TTF/DejaVuSans-Bold.ttf", 0, 0, false),
    ("/usr/share/fonts/dejavu-sans-fonts/DejaVuSans.ttf", "/usr/share/fonts/dejavu-sans-fonts/DejaVuSans-Bold.ttf", 0, 0, false),
];

/// Uses the fonts of the system. When there are none, the game uses the font in the app.
fn fonts(uses_system: bool) -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    let usual = fonts.families[&FontFamily::Proportional].clone();
    fonts.families.insert(FontFamily::Name("bold".into()), usual.clone());
    let found = FONTS.iter().filter(|_| uses_system).find_map(|(plain, bold, a, b, is_variable)| Some((std::fs::read(plain).ok()?, std::fs::read(bold).ok()?, *a, *b, *is_variable)));
    let Some((plain, bold, a, b, is_variable)) = found else { return fonts };
    for (name, bytes, index, weight, family) in [("plain", plain, a, 400.0, FontFamily::Proportional), ("bold", bold, b, 700.0, FontFamily::Name("bold".into()))] {
        let mut data = FontData { index, ..FontData::from_owned(bytes) };
        if is_variable { data.tweak.coords = egui::epaint::text::VariationCoords::new([(b"wght", weight)]); }
        fonts.font_data.insert(name.into(), Arc::new(data));
        fonts.families.insert(family, [name.to_string()].into_iter().chain(usual.clone()).collect());
    }
    fonts
}

pub fn prepare(ctx: &Context) {
    ctx.set_fonts(fonts(!crate::demo::has("--built-in-font")));
    ctx.set_theme(egui::Theme::Dark);
    ctx.all_styles_mut(|style| {
        style.interaction.selectable_labels = false;
        style.animation_time = 0.0;
        style.spacing.item_spacing = vec2(8.0, 8.0);
        style.spacing.scroll = egui::style::ScrollStyle::solid();
        let visuals = &mut style.visuals;
        visuals.override_text_color = Some(MIST);
        visuals.selection.bg_fill = AMBER.gamma_multiply(0.45);
        visuals.selection.stroke = Stroke::new(1.0, AMBER);
        visuals.extreme_bg_color = Color32::from_black_alpha(80);
        for widget in [&mut visuals.widgets.inactive, &mut visuals.widgets.hovered, &mut visuals.widgets.active, &mut visuals.widgets.noninteractive, &mut visuals.widgets.open] { widget.corner_radius = 1.into(); }
        visuals.widgets.inactive.bg_fill = MIST.gamma_multiply(0.3);
        visuals.widgets.hovered.bg_fill = MIST.gamma_multiply(0.5);
        visuals.widgets.active.bg_fill = AMBER;
    });
}

pub fn text(ui: &mut Ui, text: impl Into<String>, size: f32) -> Response { ui.label(RichText::new(text).font(plain(size))) }
pub fn colored(ui: &mut Ui, text: impl Into<String>, size: f32, color: Color32) -> Response { ui.label(RichText::new(text).font(plain(size)).color(color)) }
pub fn strong(ui: &mut Ui, text: impl Into<String>, size: f32, color: Color32) -> Response { ui.label(RichText::new(text).font(bold(size)).color(color)) }
/// A short note with a quiet color.
pub fn note(ui: &mut Ui, text: impl Into<String>) -> Response { colored(ui, text, 12.0, MIST.gamma_multiply(0.7)) }

pub fn panel_frame() -> Frame {
    Frame::new().fill(NIGHT.gamma_multiply(0.96)).inner_margin(Margin::same(22)).corner_radius(3).stroke(Stroke::new(1.0, MIST.gamma_multiply(0.14)))
}

/// The surface for a small text on top of the world.
pub fn card_frame() -> Frame { Frame::new().fill(NIGHT.gamma_multiply(0.75)).inner_margin(Margin::symmetric(12, 6)).corner_radius(3) }
/// The surface for one row of a list.
pub fn row_frame() -> Frame { Frame::new().fill(MIST.gamma_multiply(0.07)).inner_margin(Margin::same(9)).corner_radius(3) }

/// A panel in the center of the screen.
pub fn panel<R>(ctx: &Context, name: &str, content: impl FnOnce(&mut Ui) -> R) -> R {
    // Without this size, a list in the panel cannot be higher than 400 points.
    egui::Area::new(Id::unique(name)).default_size(ctx.content_rect().size()).anchor(Align2::CENTER_CENTER, Vec2::ZERO).fade_in(false).show(ctx, |ui| panel_frame().show(ui, content).inner).inner
}

/// A panel that stops all the clicks behind it.
pub fn dialog<R>(ctx: &Context, name: &str, content: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Modal::new(Id::unique(name)).frame(panel_frame().fill(NIGHT)).backdrop_color(NIGHT.gamma_multiply(0.6)).show(ctx, content).inner
}

/// A button that is only a text until the pointer is on it.
pub fn quiet_button(ui: &mut Ui, name: &str) -> Response {
    let galley = ui.painter().layout_no_wrap(name.into(), plain(13.0), MIST.gamma_multiply(0.75));
    let (rect, response) = ui.allocate_exact_size(vec2(galley.size().x + 20.0, 36.0), Sense::click());
    if response.hovered() { ui.painter().rect_filled(rect, 3.0, MIST.gamma_multiply(0.18)); }
    ui.painter().galley(rect.center() - galley.size() / 2.0, galley, MIST);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), name));
    response
}

pub fn button(ui: &mut Ui, name: &str, is_main: bool) -> Response { named_button(ui, name, is_main, name) }

/// A button with a longer name for a screen reader.
pub fn named_button(ui: &mut Ui, name: &str, is_main: bool, long_name: &str) -> Response {
    let galley = ui.painter().layout_no_wrap(name.into(), bold(14.0), if is_main { NIGHT } else { MIST });
    let (rect, response) = ui.allocate_exact_size(vec2((galley.size().x + 34.0).max(44.0), 36.0), Sense::click());
    let base = if is_main { AMBER } else { MIST.gamma_multiply(if response.hovered() { 0.24 } else { 0.13 }) };
    let fill = if is_main && response.hovered() { hex(0xFFC468) } else { base };
    let shown = if response.is_pointer_button_down_on() { rect.shrink2(rect.size() * 0.015) } else { rect };
    ui.painter().rect_filled(shown, 3.0, fill);
    ui.painter().galley(rect.center() - galley.size() / 2.0, galley, MIST);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), long_name));
    response
}

/// The strength of a wide button.
#[derive(Clone, Copy, PartialEq)]
pub enum Tone { Main, Usual, Quiet }

/// A button with the full width of its column. The name starts at the left side.
pub fn wide_button(ui: &mut Ui, name: &str, tone: Tone) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::click());
    let fill = match (tone, response.hovered()) {
        (Tone::Main, false) => AMBER,
        (Tone::Main, true) => hex(0xFFC468),
        (Tone::Usual, false) => MIST.gamma_multiply(0.13),
        (_, true) => MIST.gamma_multiply(0.24),
        (Tone::Quiet, false) => Color32::TRANSPARENT,
    };
    ui.painter().rect_filled(rect, 3.0, fill);
    ui.painter().text(pos2(rect.min.x + 14.0, rect.center().y), Align2::LEFT_CENTER, name, bold(14.0), if tone == Tone::Main { NIGHT } else { MIST });
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), tone == Tone::Main, name));
    response.clicked()
}

/// A square button with a cross. It closes the panel.
pub fn close_button(ui: &mut Ui) -> bool {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::click());
    ui.painter().rect_filled(rect, 3.0, MIST.gamma_multiply(if response.hovered() { 0.28 } else { 0.13 }));
    for step in -2..=2 {
        let step = step as f32 * 3.0;
        for y in [step, -step] { ui.painter().rect_filled(Rect::from_center_size(rect.center() + vec2(step, y), Vec2::splat(3.0)), 0.0, MIST); }
    }
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), "Close"));
    response.clicked()
}

/// The title of a panel, with the button that closes the panel. Returns true after a click on the button.
pub fn title_row(ui: &mut Ui, name: &str) -> bool {
    ui.horizontal(|ui| {
        strong(ui, name, 23.0, MIST);
        right(ui, close_button)
    }).inner
}

/// A small button for one group of a list.
pub fn pill(ui: &mut Ui, name: &str, is_on: bool) -> bool {
    let galley = ui.painter().layout_no_wrap(name.into(), bold(12.0), if is_on { NIGHT } else { MIST });
    let (rect, response) = ui.allocate_exact_size(galley.size() + vec2(16.0, 8.0), Sense::click());
    ui.painter().rect_filled(rect, 3.0, if is_on { AMBER } else { MIST.gamma_multiply(if response.hovered() { 0.24 } else { 0.11 }) });
    ui.painter().galley(rect.center() - galley.size() / 2.0, galley, MIST);
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), is_on, name));
    response.clicked()
}

pub fn named_button_if(ui: &mut Ui, is_enabled: bool, name: &str, is_main: bool, long_name: &str) -> bool { ui.add_enabled_ui(is_enabled, |ui| named_button(ui, name, is_main, long_name)).inner.clicked() }
pub fn button_if(ui: &mut Ui, is_enabled: bool, name: &str, is_main: bool) -> bool { ui.add_enabled_ui(is_enabled, |ui| button(ui, name, is_main)).inner.clicked() }

/// A switch from squares. Returns true after a change.
pub fn toggle(ui: &mut Ui, value: &mut bool, name: &str, fills_width: bool) -> bool {
    let galley = ui.painter().layout_no_wrap(name.into(), plain(14.0), MIST);
    let width = if fills_width { ui.available_width() } else { galley.size().x + 52.0 };
    let (rect, response) = ui.allocate_exact_size(vec2(width, 22.0), Sense::click());
    ui.painter().galley(pos2(rect.min.x, rect.center().y - galley.size().y / 2.0), galley, MIST);
    let slot = Rect::from_min_size(pos2(rect.max.x - 40.0, rect.center().y - 10.0), vec2(40.0, 20.0));
    ui.painter().rect_filled(slot, 0.0, if *value { AMBER } else { MIST.gamma_multiply(0.18) });
    let knob = pos2(if *value { slot.max.x - 10.0 } else { slot.min.x + 10.0 }, slot.center().y);
    ui.painter().rect_filled(Rect::from_center_size(knob, Vec2::splat(14.0)), 0.0, if *value { NIGHT } else { MIST });
    if response.clicked() { *value = !*value; }
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, ui.is_enabled(), *value, name));
    response.clicked()
}

/// A slider from squares.
pub fn slider(ui: &mut Ui, value: &mut f64, low: f64, high: f64, step: Option<f64>) {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 20.0), Sense::click_and_drag());
    let width = rect.width() - 14.0;
    if let Some(place) = response.interact_pointer_pos() {
        let new = low + ((place.x - rect.min.x - 7.0) / width).clamp(0.0, 1.0) as f64 * (high - low);
        *value = step.map_or(new, |s| (new / s).round() * s);
    }
    let x = rect.min.x + 7.0 + width * ((*value - low) / (high - low)) as f32;
    let y = rect.center().y;
    ui.painter().rect_filled(Rect::from_min_max(pos2(rect.min.x, y - 3.0), pos2(rect.max.x, y + 3.0)), 0.0, MIST.gamma_multiply(0.18));
    ui.painter().rect_filled(Rect::from_min_max(pos2(rect.min.x, y - 3.0), pos2(x, y + 3.0)), 0.0, AMBER);
    ui.painter().rect_filled(Rect::from_center_size(pos2(x, y), vec2(14.0, 18.0)), 0.0, MIST);
}

/// A field for one line of text. Returns true when the player presses Return.
pub fn field(ui: &mut Ui, value: &mut String, hint: &str, width: f32, limit: usize, wants_focus: &mut bool) -> bool {
    let edit = egui::TextEdit::singleline(value).hint_text(RichText::new(hint).font(plain(14.0)).color(MIST.gamma_multiply(0.45))).font(plain(14.0)).desired_width(width).char_limit(limit)
        .frame(Frame::new().fill(Color32::from_black_alpha(80)).corner_radius(3).inner_margin(Margin::symmetric(14, 8)));
    let response = ui.add(edit);
    if std::mem::take(wants_focus) { response.request_focus(); }
    response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))
}

/// A bar that shows a part from 0 to 1.
pub fn meter(painter: &Painter, rect: Rect, part: f32, color: Color32) {
    painter.rect_filled(rect, 0.0, Color32::from_black_alpha(130));
    let part = part.clamp(0.0, 1.0);
    if part > 0.0 { painter.rect_filled(Rect::from_min_size(rect.min, vec2((rect.width() * part).max(3.0), rect.height())), 0.0, color); }
}

pub fn outline(painter: &Painter, rect: Rect, width: f32, color: Color32) { painter.rect_stroke(rect, 0.0, Stroke::new(width, color), StrokeKind::Inside); }

/// Puts the content at the right end of a row.
pub fn right<R>(ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> R { ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), content).inner }

#[cfg(test)]
mod tests {
    use super::*;

    /// A computer without a known font must also show text.
    #[test]
    fn the_app_has_its_own_font() {
        let ctx = Context::default();
        ctx.set_fonts(fonts(false));
        let mut width = 0.0;
        let mut output = ctx.run_pass(egui::RawInput::default(), |ctx| width = ctx.debug_painter().layout_no_wrap("Glimmer".into(), bold(20.0), MIST).size().x);
        output.textures_delta.clear();
        assert!(width > 40.0);
        for family in [FontFamily::Proportional, FontFamily::Name("bold".into())] { assert!(!fonts(true).families[&family].is_empty()); }
    }
}
