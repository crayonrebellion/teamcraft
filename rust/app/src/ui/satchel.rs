//! The satchel, the open chest, the armor, and the recipes.

use super::*;
use egui::{Sense, Ui, vec2};

/// The place for a name tag at the workbench. The tag stays in the satchel until it has a name.
const TAG_PLACE: ItemPlace = ItemPlace { is_in_chest: false, slot: 250 };
const SIDE: f32 = 48.0;

pub fn show(ctx: &Context, session: &mut Session, panels: &mut Panels, pictures: &mut Pictures) {
    panels.places.clear();
    let is_chest = session.client.chest.is_some();
    panel(ctx, "satchel", |ui| {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 22.0;
            ui.vertical(|ui| {
                ui.set_width(430.0);
                ui.spacing_mut().item_spacing = vec2(6.0, 7.0);
                items(ui, session, panels, pictures);
            });
            if !is_chest { ui.vertical(|ui| recipes(ui, session, panels, pictures)); }
        });
    });
    // The player releases the item above its new place.
    let pointer = ctx.input(|i| i.pointer.latest_pos());
    if let (Some((from, stack)), Some(point)) = (panels.drag.clone(), pointer) {
        let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, egui::Id::unique("moved item")));
        pictures.stack(&painter, Rect::from_center_size(point, Vec2::splat(SIDE)), &stack, 1.0);
        panels.hover = None;
        if !ctx.input(|i| i.pointer.any_down()) {
            panels.drag = None;
            if let Some(to) = goal(panels, point) { move_item(ctx, session, panels, from, to); }
        }
    }
}

fn goal(panels: &Panels, point: Pos2) -> Option<ItemPlace> { panels.places.iter().find(|(_, rect)| rect.expand(3.0).contains(point)).map(|(place, _)| *place) }

fn items(ui: &mut Ui, session: &mut Session, panels: &mut Panels, pictures: &mut Pictures) {
    if let Some((place, chest)) = session.client.chest.clone() {
        // The title is the name of the furniture that holds the items.
        let name = session.client.at(place).filter(|b| b.kind().is_storage()).map_or("Chest", |b| b.definition().name.as_str());
        strong(ui, name, 18.0, MIST);
        grid(ui, session, panels, pictures, &chest, 0..chest.slots().len(), ItemPlace::chest);
    }
    strong(ui, "Satchel", 18.0, MIST);
    let satchel = session.client.satchel.clone();
    grid(ui, session, panels, pictures, &satchel, Satchel::BAR_COUNT..Satchel::PLAYER_COUNT, ItemPlace::satchel);
    note(ui, "Bar");
    grid(ui, session, panels, pictures, &satchel, 0..Satchel::BAR_COUNT, ItemPlace::satchel);
    if session.client.chest.is_none() {
        armor(ui, session, panels, pictures);
        if session.stations.contains(&Station::Workbench) { name_tag(ui, session, panels, pictures); }
    }
    ui.horizontal(|ui| {
        let half_key = if cfg!(target_os = "macos") { "Option" } else { "Alt" };
        let hint = if panels.source.is_none() && panels.drag.is_none() { "Drag an item to its new place. You can also click the item, and then click the place.".into() } else { format!("Hold {half_key} to move one half.") };
        ui.vertical(|ui| {
            ui.set_width(330.0);
            note(ui, hint);
        });
        right(ui, |ui| {
            let slot = panels.source.filter(|s| !s.is_in_chest && s.armor_part().is_none() && *s != TAG_PLACE).map(|s| s.slot as usize);
            if button_if(ui, slot.is_some(), "Drop", false) {
                if let Some((slot, stack)) = slot.and_then(|s| Some((s, session.client.satchel.get(s)?))) { session.client.drop_item(slot, stack.count); }
                panels.source = None;
            }
        });
    });
}

#[allow(clippy::too_many_arguments)]
fn grid(ui: &mut Ui, session: &mut Session, panels: &mut Panels, pictures: &mut Pictures, satchel: &Satchel, slots: std::ops::Range<usize>, make: fn(usize) -> ItemPlace) {
    for row in slots.collect::<Vec<_>>().chunks(8) {
        ui.horizontal(|ui| for slot in row { place(ui, session, panels, pictures, make(*slot), satchel.get(*slot), ""); });
    }
}

fn place(ui: &mut Ui, session: &mut Session, panels: &mut Panels, pictures: &mut Pictures, place: ItemPlace, stack: Option<&ItemStack>, hint: &str) {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(SIDE), Sense::click_and_drag());
    panels.places.push((place, rect));
    let is_dragged = panels.drag.as_ref().is_some_and(|d| d.0 == place);
    let is_goal = panels.drag.is_some() && ui.input(|i| i.pointer.latest_pos()).is_some_and(|p| rect.expand(3.0).contains(p));
    let is_marked = panels.source == Some(place) || is_dragged || is_goal;
    ui.painter().rect_filled(rect, 3.0, MIST.gamma_multiply(if is_marked { 0.3 } else { 0.09 }));
    match stack {
        Some(stack) => pictures.stack(ui.painter(), rect, stack, if is_dragged { 0.3 } else { 1.0 }),
        None => {
            let mut job = egui::text::LayoutJob::simple(hint.into(), plain(10.0), MIST.gamma_multiply(0.5), 44.0);
            job.halign = egui::Align::Center;
            let galley = ui.painter().layout_job(job);
            ui.painter().galley(rect.center() - vec2(0.0, galley.size().y / 2.0), galley, MIST);
        }
    }
    if is_marked { outline(ui.painter(), rect, 2.0, AMBER); }
    panels.name(&response, stack);
    if response.drag_started() && let Some(stack) = stack { (panels.source, panels.drag) = (None, Some((place, stack.clone()))); }
    if response.clicked() {
        match panels.source.take() {
            Some(from) => move_item(ui.ctx(), session, panels, from, place),
            // A click on the tag in the workbench takes it back.
            None if place == TAG_PLACE => panels.tag_slot = None,
            None => panels.source = stack.map(|_| place),
        }
    }
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, stack.map_or(hint.to_string(), |s| format!("{} {}", s.count, title(s)))));
}

fn move_item(ctx: &Context, session: &mut Session, panels: &mut Panels, from: ItemPlace, to: ItemPlace) {
    if from == TAG_PLACE { panels.tag_slot = None; return; }
    let (client, slot) = (&session.client, from.slot as usize);
    if to == TAG_PLACE {
        let is_tag = !from.is_in_chest && client.satchel.get(slot).is_some_and(|s| s.item.as_thing() == Some(Thing::NameTag));
        if is_tag { (panels.tag_slot, panels.wants_focus) = (Some(slot), true); }
        return;
    }
    let stack = match from.armor_part() {
        Some(part) => client.armor.get(part as usize),
        None if from.is_in_chest => client.chest.as_ref().and_then(|c| c.1.get(slot)),
        None => client.satchel.get(slot),
    };
    let Some(count) = stack.map(|s| s.count).filter(|_| from != to) else { return };
    client.move_item(from, to, if ctx.input(|i| i.modifiers.alt) { (count / 2).max(1) } else { count });
}

/// The four places for the armor of the player.
fn armor(ui: &mut Ui, session: &mut Session, panels: &mut Panels, pictures: &mut Pictures) {
    note(ui, "Armor");
    let armor = session.client.armor.clone();
    ui.horizontal(|ui| {
        for (part, hint) in ArmorPart::ALL.iter().zip(["Helmet", "Vest", "Leg guards", "Boots"]) { place(ui, session, panels, pictures, ItemPlace::armor(*part), armor.get(*part as usize), hint); }
        ui.add_space(6.0);
        note(ui, format!("It stops {:.0} percent of the damage.", (armor.protection() * 100.0).abs()));
    });
}

/// The place for a name tag, with a text field for the name.
fn name_tag(ui: &mut Ui, session: &mut Session, panels: &mut Panels, pictures: &mut Pictures) {
    note(ui, "Name tag");
    let tag = panels.tag_slot.and_then(|slot| session.client.satchel.get(slot)).filter(|s| s.item.as_thing() == Some(Thing::NameTag)).cloned();
    ui.horizontal(|ui| {
        place(ui, session, panels, pictures, TAG_PLACE, tag.as_ref(), "Tag");
        let Some(slot) = panels.tag_slot.filter(|_| tag.is_some()) else { note(ui, "Put a name tag here to write a name on it."); return };
        let is_ready = ItemStack::name_tag(&panels.text, 1).is_some();
        let wants = field(ui, &mut panels.text, "Name", 200.0, ItemStack::LABEL_LIMIT, &mut panels.wants_focus) | button_if(ui, is_ready, "Write Name", true);
        if wants && is_ready {
            session.write_name(slot, &std::mem::take(&mut panels.text));
            panels.tag_slot = None;
        }
    });
}

fn recipes(ui: &mut Ui, session: &mut Session, panels: &mut Panels, pictures: &mut Pictures) {
    ui.set_width(390.0);
    ui.horizontal(|ui| {
        strong(ui, "Recipes", 18.0, MIST);
        right(ui, |ui| toggle(ui, &mut panels.shows_only_possible, "Ready now", false));
    });
    field(ui, &mut panels.search, "Search", 390.0, 40, &mut false);
    let search = panels.search.to_lowercase();
    let mut made = None;
    egui::ScrollArea::vertical().auto_shrink(false).max_height(345.0).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 7.0;
        for recipe in Recipe::all() {
            let has_station = recipe.fits(session.stations.iter().copied());
            if !recipe.result.item.name().to_lowercase().contains(&search) { continue; }
            // The test of all recipes needs time, so the game does it only for the visible rows and for the filter.
            if panels.shows_only_possible && !(has_station && session.client.satchel.can_make(recipe)) { continue; }
            let height = 18.0 + 18.0 + (15.0 + 2.0) * (recipe.ingredients.len() + !has_station as usize) as f32;
            let area = Rect::from_min_size(ui.next_widget_position(), vec2(ui.available_width(), height.max(60.0)));
            if !ui.is_rect_visible(area) { ui.allocate_space(area.size()); continue; }
            if row(ui, session, panels, pictures, recipe, has_station) { made = Some(recipe); }
        }
    });
    if let Some(recipe) = made { session.make(recipe); }
}

fn row(ui: &mut Ui, session: &Session, panels: &mut Panels, pictures: &mut Pictures, recipe: &Recipe, has_station: bool) -> bool {
    let is_ready = has_station && session.client.satchel.can_make(recipe);
    let height = 18.0 + (15.0 + 2.0) * (recipe.ingredients.len() + !has_station as usize) as f32;
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), (height + 18.0).max(60.0)), Sense::hover());
    ui.painter().rect_filled(rect, 3.0, MIST.gamma_multiply(0.07));
    let picture = Rect::from_min_size(egui::pos2(rect.min.x + 8.0, rect.center().y - 21.0), Vec2::splat(42.0));
    pictures.stack(ui.painter(), picture, &recipe.result, 1.0);
    let hover = ui.interact(picture, ui.scope_id().with(("recipe", recipe.id)), Sense::hover());
    panels.name(&hover, Some(&recipe.result));
    let (x, mut y) = (rect.min.x + 60.0, rect.center().y - height / 2.0);
    let mut line = |text: String, font, step: f32, color| { ui.painter().text(egui::pos2(x, y), egui::Align2::LEFT_TOP, text, font, color); y += step; };
    line(recipe.result.item.name(), bold(13.5), 18.0, MIST);
    for part in &recipe.ingredients {
        let amount = session.client.satchel.count_any(part);
        line(format!("{} {}/{}", part.name, amount.min(99), part.count), plain(12.0), 17.0, if amount >= part.count as usize { MIST.gamma_multiply(0.75) } else { MISSING });
    }
    if !has_station && let Some(block) = recipe.station.block() { line(format!("Stand near a {}{}", block.definition().name, if recipe.is_meal() { " or a Stove" } else { "" }), plain(12.0), 17.0, MISSING); }
    let place = Rect::from_min_max(egui::pos2(rect.max.x - 82.0, rect.center().y - 18.0), egui::pos2(rect.max.x - 10.0, rect.center().y + 18.0));
    ui.scope_builder(egui::UiBuilder::new().max_rect(place).id_salt(("make", recipe.id)), |ui| named_button_if(ui, is_ready, "Make", is_ready, &format!("Make {}", recipe.result.item.name()))).inner
}
