//! The items that a player can make. A click on an item shows its materials.

use super::*;
use egui::{Align2, Sense, Ui, pos2, vec2};

const TILE: f32 = 46.0;
const COLUMNS: usize = 6;
const GRID_WIDTH: f32 = 330.0;
const PAGE_WIDTH: f32 = 296.0;
/// The largest number of times that one click can make an item.
const LARGEST_AMOUNT: usize = 20;

/// Returns true when the player closes the panel.
pub fn show(ui: &mut Ui, session: &mut Session, panels: &mut Panels, pictures: &mut Pictures) -> bool {
    ui.vertical(|ui| grid(ui, session, panels, pictures));
    ui.vertical(|ui| {
        ui.set_width(PAGE_WIDTH);
        ui.spacing_mut().item_spacing.y = 7.0;
        // The button stays in the corner, and the page continues to use the space on its left side.
        let corner = Rect::from_min_size(ui.max_rect().min + vec2(PAGE_WIDTH - 30.0, 0.0), Vec2::splat(30.0));
        let closes = close_button(&mut ui.new_child(egui::UiBuilder::new().max_rect(corner)));
        page(ui, session, panels, pictures);
        closes
    }).inner
}

/// All items of the group as pictures. The player can make the bright items now.
fn grid(ui: &mut Ui, session: &Session, panels: &mut Panels, pictures: &mut Pictures) {
    ui.set_width(GRID_WIDTH);
    ui.horizontal(|ui| {
        strong(ui, "Make items", 18.0, MIST);
        right(ui, |ui| toggle(ui, &mut panels.shows_only_possible, "Ready now", false));
    });
    field(ui, &mut panels.search, "Search", GRID_WIDTH, 40, &mut false);
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing = vec2(5.0, 5.0);
        ui.horizontal_wrapped(|ui| {
            if pill(ui, "All", panels.group.is_none()) { panels.group = None; }
            for group in Group::ALL { if pill(ui, group.name(), panels.group == Some(*group)) { panels.group = Some(*group); } }
        });
    });
    let search = panels.search.to_lowercase();
    let is_ready = |recipe: &Recipe| recipe.fits(session.stations.iter().copied()) && session.client.satchel.can_make(recipe);
    let list: Vec<&Recipe> = Recipe::all().iter().filter(|r| {
        panels.group.is_none_or(|g| Group::of(r.result.item) == g) && r.result.item.name().to_lowercase().contains(&search) && (!panels.shows_only_possible || is_ready(r))
    }).collect();
    if list.is_empty() { note(ui, if panels.shows_only_possible { "You cannot make an item here with the materials in your satchel." } else { "No item has this name." }); }
    egui::ScrollArea::vertical().auto_shrink(false).max_height(330.0).show_rows(ui, TILE, list.len().div_ceil(COLUMNS), |ui, rows| {
        ui.spacing_mut().item_spacing.x = 6.0;
        for row in rows {
            ui.horizontal(|ui| for recipe in list.iter().skip(row * COLUMNS).take(COLUMNS) {
                let item = recipe.result.item;
                let (rect, response) = ui.allocate_exact_size(Vec2::splat(TILE), Sense::click());
                let (is_open, is_ready) = (panels.pages.first() == Some(&item), is_ready(recipe));
                ui.painter().rect_filled(rect, 3.0, MIST.gamma_multiply(if is_open { 0.3 } else if response.hovered() { 0.2 } else if is_ready { 0.14 } else { 0.05 }));
                pictures.stack(ui.painter(), rect, &recipe.result, if is_ready { 1.0 } else { 0.42 });
                if is_open { outline(ui.painter(), rect, 2.0, AMBER); }
                panels.kind_name(&response, item);
                response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("Recipe {}", item.name())));
                if response.clicked() { (panels.pages, panels.amount) = (vec![item], 1); }
            });
        }
    });
}

/// The large panel for one item: its use, its materials, and the button that makes it.
fn page(ui: &mut Ui, session: &mut Session, panels: &mut Panels, pictures: &mut Pictures) {
    // The panel opens with the item that the player wants to remember.
    let Some(item) = panels.pages.last().copied().or(session.wish) else {
        strong(ui, "What will you make?", 18.0, MIST);
        ui.add_space(4.0);
        text(ui, "Click an item on the left. This panel then shows what you need, and where you find it.", 13.0);
        return;
    };
    let recipe = advice::recipe(item);
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(66.0), Sense::hover());
        ui.painter().rect_filled(rect, 3.0, MIST.gamma_multiply(0.1));
        pictures.stack(ui.painter(), rect, &recipe.map_or(ItemStack::new(item, 1), |r| r.result.with_look(panels.look)), 1.0);
        ui.vertical(|ui| {
            ui.set_width(PAGE_WIDTH - 76.0 - 34.0);
            ui.spacing_mut().item_spacing.y = 2.0;
            strong(ui, item.name(), 18.0, MIST);
            if recipe.is_some() { note(ui, advice::use_of(item)); }
        });
    });
    if panels.pages.len() > 1 && button(ui, &format!("Back to {}", panels.pages[panels.pages.len() - 2].name()), false).clicked() {
        panels.pages.pop();
        panels.amount = 1;
        return;
    }
    let Some(recipe) = recipe else {
        strong(ui, "Where to find it", 14.0, AMBER);
        text(ui, advice::source(item).unwrap_or("You find it in the world."), 14.0);
        return;
    };
    let amount = panels.amount.max(1);
    strong(ui, "You need", 14.0, AMBER);
    let mut next = None;
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 5.0;
        for part in &recipe.ingredients { if let Some(item) = material(ui, session, pictures, part, amount) { next = Some(item); } }
    });
    if let Some(next) = next { (panels.pages, panels.amount) = ([if panels.pages.is_empty() { vec![item] } else { std::mem::take(&mut panels.pages) }, vec![next]].concat(), 1); return; }
    note(ui, "Click a material to see how you get it.");
    let has_station = recipe.fits(session.stations.iter().copied());
    if let Some(block) = recipe.station.block() {
        let name = format!("{}{}", block.definition().name, if recipe.is_meal() { " or a Stove" } else { "" });
        if has_station { colored(ui, format!("You are near a {name}."), 13.0, GREEN) } else { colored(ui, format!("Stand near a {name}."), 13.0, MISSING) };
    }
    looks(ui, panels, pictures, item);
    let largest = session.client.satchel.make_count(recipe, LARGEST_AMOUNT);
    let is_ready = has_station && largest >= amount;
    ui.horizontal(|ui| {
        if button_if(ui, amount > 1, "\u{2212}", false) { panels.amount = amount - 1; }
        let count = amount as u16 * recipe.result.count;
        let (rect, _) = ui.allocate_exact_size(vec2(34.0, 36.0), Sense::hover());
        ui.painter().text(rect.center(), Align2::CENTER_CENTER, count, bold(16.0), MIST);
        if named_button_if(ui, amount < largest, "+", false, "One more") { panels.amount = amount + 1; }
        if named_button_if(ui, is_ready, "Make", is_ready, &format!("Make {}", item.name())) {
            session.make(recipe, panels.look, amount);
            panels.amount = 1;
        }
    });
    let mut is_remembered = session.wish == Some(item);
    if toggle(ui, &mut is_remembered, "Remember on the screen", true) {
        session.remember(is_remembered.then_some(item));
        // The page stays open when the player turns the list off.
        if panels.pages.is_empty() { panels.pages = vec![item]; }
    }
}

/// A row with all colors or pictures of the item. The player selects one of them without a price.
fn looks(ui: &mut Ui, panels: &mut Panels, pictures: &mut Pictures, item: Item) {
    let Some(word) = item.as_block().and_then(furniture::look_word) else { return };
    strong(ui, format!("Select a {word}"), 14.0, AMBER);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        for choice in item.looks() {
            let (rect, response) = ui.allocate_exact_size(Vec2::splat((PAGE_WIDTH - 28.0) / 8.0), Sense::click());
            let is_on = choice.look() == panels.look;
            ui.painter().rect_filled(rect, 3.0, MIST.gamma_multiply(if is_on { 0.3 } else if response.hovered() { 0.2 } else { 0.08 }));
            pictures.stack(ui.painter(), rect, &ItemStack::new(choice, 1), 1.0);
            if is_on { outline(ui.painter(), rect, 2.0, AMBER); }
            panels.name(&response, Some(&ItemStack::new(choice, 1)));
            response.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, is_on, choice.full_name()));
            if response.clicked() { panels.look = choice.look(); }
        }
    });
}

/// One material with the number that the player has. Returns the item after a click.
fn material(ui: &mut Ui, session: &Session, pictures: &mut Pictures, part: &Ingredient, amount: usize) -> Option<Item> {
    let (has, needs) = (session.client.satchel.count_any(part), part.count as usize * amount);
    let (rect, response) = ui.allocate_exact_size(vec2(PAGE_WIDTH, 38.0), Sense::click());
    ui.painter().rect_filled(rect, 3.0, MIST.gamma_multiply(if response.hovered() { 0.18 } else { 0.07 }));
    // More than one kind of wood can be correct. The picture shows the kind that the player has.
    let item = *part.options.iter().max_by_key(|i| (session.client.satchel.count(**i), std::cmp::Reverse(i.raw())))?;
    pictures.stack(ui.painter(), Rect::from_min_size(rect.min + vec2(4.0, 2.0), Vec2::splat(34.0)), &ItemStack::new(item, 1), 1.0);
    let y = rect.center().y;
    ui.painter().text(pos2(rect.min.x + 46.0, y), Align2::LEFT_CENTER, &part.name, bold(13.5), MIST);
    ui.painter().text(pos2(rect.max.x - 10.0, y), Align2::RIGHT_CENTER, format!("{} of {needs}", has.min(999)), bold(13.5), if has >= needs { GREEN } else { MISSING });
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("Material {}", part.name)));
    response.clicked().then_some(item)
}
