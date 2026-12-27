//! All blocks and items of a creative world.

use super::*;
use Thing as T;

const COLUMNS: usize = 8;

/// The items that are useful in a creative world. Most of them are for animals.
const THINGS: [Thing; 27] = [
    T::Apple, T::Bone, T::Glimmerfin, T::Honeycomb, T::RawPoultry, T::Grain, T::GrainSeed, T::Berries, T::Stick, T::Shears, T::IronBlade,
    T::CopperPetArmor, T::IronPetArmor, T::StarglassPetArmor, T::NameTag, T::Leash,
    T::Carrot, T::Potato, T::Tomato, T::Corn, T::Strawberry, T::Pumpkin, T::BakedPotato, T::RoastedCorn, T::VegetableStew, T::PumpkinPie, T::FruitSalad,
];

fn items(search: &str, group: Option<Group>) -> Vec<Item> {
    let kinds = || BlockKind::ALL.iter().copied().filter(|k| k.definition().is_breakable() && k.usual_kind() == *k);
    // The furniture comes before the other blocks.
    let blocks = kinds().filter(|k| k.is_furniture()).chain(kinds().filter(|k| !k.is_furniture())).map(Item::block);
    let search = search.to_lowercase();
    THINGS.into_iter().map(Item::thing).chain(blocks).filter(|i| group.is_none_or(|g| Group::of(*i) == g) && i.name().to_lowercase().contains(&search)).collect()
}

pub fn show(ctx: &Context, session: &mut Session, panels: &mut Panels, pictures: &mut Pictures) {
    let (mut chosen, mut closes) = (None, false);
    panel(ctx, "blocks", |ui| {
        ui.set_width(COLUMNS as f32 * 94.0 + 6.0);
        ui.horizontal(|ui| {
            strong(ui, "Blocks and items", 23.0, MIST);
            right(ui, |ui| {
                closes = close_button(ui);
                field(ui, &mut panels.search, "Search", 200.0, 40, &mut false);
            });
        });
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 5.0;
            if pill(ui, "All", panels.group.is_none()) { panels.group = None; }
            for group in Group::ALL { if pill(ui, group.name(), panels.group == Some(*group)) { panels.group = Some(*group); } }
        });
        ui.add_space(4.0);
        let items = items(&panels.search, panels.group);
        if items.is_empty() { note(ui, "No item in this group has this name."); }
        let (tile, columns) = (egui::vec2(86.0, 92.0), COLUMNS);
        let height = 460f32.min(ctx.content_rect().height() - 190.0);
        egui::ScrollArea::vertical().auto_shrink(false).max_height(height).show_rows(ui, tile.y, items.len().div_ceil(columns), |ui, rows| {
            for row in rows {
                ui.horizontal(|ui| {
                    for item in items.iter().skip(row * columns).take(columns) {
                        let (rect, response) = ui.allocate_exact_size(tile, egui::Sense::click());
                        ui.painter().rect_filled(rect, 3.0, MIST.gamma_multiply(if response.hovered() { 0.18 } else { 0.08 }));
                        let picture = pictures.get(ctx, *item);
                        ui.painter().image(picture, Rect::from_center_size(rect.min + egui::vec2(43.0, 30.0), Vec2::splat(46.0)), WHOLE, Color32::WHITE);
                        let mut job = egui::text::LayoutJob::simple(item.name(), plain(11.5), MIST, 78.0);
                        (job.halign, job.wrap.max_rows) = (egui::Align::Center, 2);
                        ui.painter().galley(egui::pos2(rect.center().x, rect.min.y + 58.0), ui.painter().layout_job(job), MIST);
                        panels.name(&response, Some(&ItemStack::new(*item, 1)));
                        if response.clicked() { chosen = Some(*item); }
                    }
                });
            }
        });
    });
    if let Some(item) = chosen {
        session.choose(item);
        closes = true;
    }
    if closes { session.close_panel(); }
}
