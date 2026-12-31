//! The other panels: the pause, the runes, the trade, and the names of the pets.

use super::*;
use crate::session::{Hosting, cell};
use egui::{RichText, Ui, vec2};

/// The addresses of this computer on the home network.
fn local_addresses() -> Vec<String> {
    let all = if_addrs::get_if_addrs().unwrap_or_default();
    all.iter().filter(|i| !i.is_loopback() && !i.is_link_local()).filter_map(|i| match i.ip() { std::net::IpAddr::V4(ip) if ip.is_private() => Some(ip.to_string()), _ => None }).collect()
}

/// Returns true when the player leaves the world.
pub fn pause(ctx: &Context, session: &mut Session, panels: &mut Panels) -> bool {
    let (mut leaves, mut next) = (false, None);
    let is_host = session.hosting.is_some();
    panel(ctx, "pause", |ui| {
        ui.set_width(if is_host { 660.0 } else { 300.0 });
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 30.0;
            ui.vertical(|ui| {
                ui.set_width(if is_host { 250.0 } else { 300.0 });
                strong(ui, "Rest stop", 28.0, MIST);
                note(ui, &session.client.world_name);
                ui.add_space(8.0);
                if wide_button(ui, "Continue", Tone::Main) { next = Some(Panel::None); }
                if wide_button(ui, "Settings", Tone::Usual) { next = Some(Panel::Settings); }
                if wide_button(ui, "Keys and controls", Tone::Usual) { (next, panels.options.topic) = (Some(Panel::Settings), options::Topic::Keys); }
                ui.add_space(10.0);
                leaves = wide_button(ui, "Leave the World", Tone::Quiet);
            });
            if let Some(hosting) = &session.hosting {
                ui.vertical(|ui| {
                    ui.set_width(380.0);
                    family(ui, hosting, session);
                    ui.add_space(4.0);
                    host_options(ui, hosting, cell(session.body.position), session.client.is_creative, &mut panels.rules);
                });
            }
        });
        ui.add_space(6.0);
        ui.spacing_mut().item_spacing.y = 3.0;
        for line in [&vec![format!("{} frames each second", session.frames_per_second)], &panels.speed].into_iter().flatten() { colored(ui, line, 11.0, MIST.gamma_multiply(0.55)); }
    });
    if let Some(next) = next { session.open(next); }
    leaves
}

/// The code and the addresses of the world, and the players in it.
fn family(ui: &mut Ui, hosting: &Hosting, session: &Session) {
    row_frame().inner_margin(14).show(ui, |ui| {
        ui.set_width(352.0);
        ui.spacing_mut().item_spacing.y = 4.0;
        if hosting.listener.is_none() {
            strong(ui, "Only you can play in this world", 14.0, AMBER);
            note(ui, "Turn on \"Family can join\" on the first screen before you open the world.");
            return;
        }
        ui.horizontal(|ui| {
            strong(ui, "Family code", 14.0, AMBER);
            right(ui, |ui| ui.add(egui::Label::new(RichText::new(&hosting.code).font(bold(34.0)).color(MIST)).selectable(true)));
        });
        note(ui, "Your family finds this world on the first screen.");
        for address in local_addresses() {
            ui.horizontal(|ui| {
                note(ui, "Address");
                right(ui, |ui| ui.add(egui::Label::new(RichText::new(format!("{address}:{}", hosting.port)).font(plain(13.0))).selectable(true)));
            });
        }
        if !session.client.players.is_empty() {
            let names: Vec<&str> = session.client.players.values().map(|p| p.name.as_str()).collect();
            text(ui, format!("With you: {}", names.join(", ")), 13.0);
        }
    });
}

/// The rules that only the host can change. The panel reads them one time, because the host works in a different thread.
fn host_options(ui: &mut Ui, hosting: &Hosting, place: BlockPosition, is_creative: bool, rules: &mut Option<HostRules>) {
    let rules = rules.get_or_insert_with(|| {
        let host = hosting.host.lock();
        HostRules { is_peaceful: host.settings.is_peaceful, hurts_players: host.settings.hurts_players, keeps_items: host.settings.keeps_items, is_guarded: host.is_guarded(place) }
    });
    let old = *rules;
    strong(ui, "Host options", 14.0, AMBER);
    if !is_creative {
        toggle(ui, &mut rules.is_peaceful, "Peaceful world", true);
        toggle(ui, &mut rules.hurts_players, "Players can hurt each other", true);
        toggle(ui, &mut rules.keeps_items, "Keep items after a rest", true);
    }
    toggle(ui, &mut rules.is_guarded, "Guard this area", true);
    note(ui, format!("In a guarded area, only you can change blocks and open chests. It goes {} blocks to each side.", WorldSettings::GUARD_DISTANCE));
    if *rules == old { return; }
    let mut host = hosting.host.lock();
    (host.settings.is_peaceful, host.settings.hurts_players, host.settings.keeps_items) = (rules.is_peaceful, rules.hurts_players, rules.keeps_items);
    if host.is_guarded(place) != rules.is_guarded { host.toggle_guard(place); }
}

/// The rune table: the player selects a tool and then a rune.
pub fn runes(ctx: &Context, session: &mut Session, panels: &mut Panels, pictures: &mut Pictures) {
    let (mut chosen, mut closes) = (None, false);
    panel(ctx, "runes", |ui| {
        ui.set_width(520.0);
        ui.horizontal(|ui| {
            strong(ui, "Rune table", 23.0, MIST);
            right(ui, |ui| {
                closes = close_button(ui);
                ui.add_space(6.0);
                strong(ui, format!("{} glimmer", session.client.glimmer), 14.0, BLUE);
            });
        });
        let satchel = &session.client.satchel;
        let tools: Vec<(usize, &ItemStack)> = satchel.slots().iter().enumerate().filter_map(|(i, s)| s.as_ref().filter(|s| s.item.tool().is_some()).map(|s| (i, s))).collect();
        if panels.rune_slot.is_none() { panels.rune_slot = tools.first().map(|t| t.0); }
        if tools.is_empty() { text(ui, "Bring a tool or a blade in your satchel.", 14.0); }
        ui.horizontal(|ui| {
            for (slot, stack) in tools.iter().take(9) {
                let (rect, response) = ui.allocate_exact_size(Vec2::splat(50.0), egui::Sense::click());
                let is_selected = panels.rune_slot == Some(*slot);
                ui.painter().rect_filled(rect, 3.0, MIST.gamma_multiply(if is_selected { 0.3 } else { 0.09 }));
                pictures.stack(ui.painter(), rect, stack, 1.0);
                if is_selected { outline(ui.painter(), rect, 2.0, AMBER); }
                panels.name(&response, Some(stack));
                if response.clicked() { panels.rune_slot = Some(*slot); }
            }
        });
        if let Some((slot, stack, tool)) = panels.rune_slot.and_then(|slot| Some((slot, satchel.get(slot)?, satchel.get(slot)?.tool()?))) {
            strong(ui, title(stack), 15.0, AMBER);
            for rune in Rune::ALL.iter().copied().filter(|r| r.fits(&tool)) {
                let level = if stack.rune() == Some(rune) { stack.rune_level() + 1 } else { 1 };
                let (glimmer, price) = Rune::price(level.min(3));
                let is_ready = level <= 3 && session.client.glimmer >= glimmer && satchel.count_any(&price) >= price.count as usize;
                row_frame().show(ui, |ui| ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        strong(ui, format!("{} {}", rune.name(), level.min(3)), 14.0, MIST);
                        text(ui, rune.about(), 13.0);
                        let words = if level > 3 { "This rune has the highest level.".into() } else { format!("{glimmer} glimmer, {} {}", price.count, price.name) };
                        colored(ui, words, 12.0, if is_ready || level > 3 { MIST.gamma_multiply(0.75) } else { MISSING });
                    });
                    right(ui, |ui| if named_button_if(ui, is_ready, "Engrave", is_ready, &format!("Engrave {}", rune.name())) { chosen = Some((slot, rune)); });
                }));
            }
        }
        note(ui, "You get glimmer when you dig ore, win against creatures, and harvest grain.");
    });
    if let Some((slot, rune)) = chosen { session.engrave(slot, rune); }
    if closes { session.close_panel(); }
}

/// The offers of a villager: items for items.
pub fn trade(ctx: &Context, session: &mut Session, panels: &mut Panels, pictures: &mut Pictures) {
    let Some((villager, job)) = session.trader else { return };
    let (mut chosen, mut closes) = (None, false);
    panel(ctx, "trade", |ui| {
        ui.set_width(520.0);
        closes = title_row(ui, job.name());
        colored(ui, job.greeting(), 14.0, AMBER);
        for offer in session.offers() {
            let satchel = &session.client.satchel;
            let is_ready = !session.client.is_creative && satchel.can_make(&offer.recipe);
            let height = (36.0 * offer.recipe.ingredients.len() as f32).max(46.0);
            row_frame().show(ui, |ui| ui.allocate_ui_with_layout(vec2(500.0, height), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                ui.vertical(|ui| {
                    ui.set_width(150.0);
                    ui.spacing_mut().item_spacing.y = 2.0;
                    for part in &offer.recipe.ingredients {
                        let amount = satchel.count_any(part);
                        strong(ui, format!("{} {}", part.count, part.name), 14.0, MIST);
                        colored(ui, format!("You have {amount}"), 12.0, if amount >= part.count as usize { MIST.gamma_multiply(0.75) } else { MISSING });
                    }
                });
                strong(ui, "\u{2192}", 18.0, AMBER);
                let (rect, response) = ui.allocate_exact_size(Vec2::splat(46.0), egui::Sense::hover());
                pictures.stack(ui.painter(), rect, &offer.recipe.result, 1.0);
                panels.name(&response, Some(&offer.recipe.result));
                strong(ui, offer.recipe.result.item.full_name(), 14.0, MIST);
                right(ui, |ui| if named_button_if(ui, is_ready, "Trade", is_ready, &format!("Trade for {}", offer.recipe.result.item.full_name())) { chosen = Some(offer); });
            }));
        }
        note(ui, if session.client.is_creative { "You can trade in a survival world.".into() } else { format!("You give the items on the left, and you get the item on the right. The offers change every {} days.", Trade::PERIOD) });
    });
    if let Some(offer) = chosen {
        session.play(teamcraft_audio::Sound::Make, 0.6);
        session.client.trade(villager, offer);
    }
    if closes { session.close_panel(); }
}

/// The name of a pet in a creative world.
pub fn pet_name(ctx: &Context, session: &mut Session, panels: &mut Panels) {
    let (mut closes, mut gives) = (false, false);
    panel(ctx, "pet name", |ui| {
        ui.set_width(360.0);
        let is_new = session.names_a_new_dragon();
        strong(ui, if is_new { "Your dragon is here!" } else { "Name of your pet" }, 23.0, MIST);
        if is_new { text(ui, "A baby dragon came out of the egg. Give it a name. It needs food to grow.", 14.0); }
        gives = field(ui, &mut panels.text, "Name", 360.0, ItemStack::LABEL_LIMIT, &mut panels.wants_focus);
        let is_ready = ItemStack::name_tag(&panels.text, 1).is_some();
        right_row(ui, |ui| {
            gives |= button_if(ui, is_ready, "Give Name", true);
            closes = button(ui, "Cancel", false).clicked();
        });
        gives &= is_ready;
    });
    if gives { session.name_pet(&panels.text); } else if closes { session.close_panel(); }
}

/// A row of buttons that starts on the right side.
pub fn right_row<R>(ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> R { ui.horizontal(|ui| right(ui, content)).inner }

pub fn faint(ctx: &Context, session: &mut Session) {
    let reason = session.client.faint_reason.clone().unwrap_or_default();
    let wakes = dialog(ctx, "faint", |ui| {
        ui.vertical_centered(|ui| {
            ui.set_width(340.0);
            strong(ui, "You need a rest", 28.0, MIST);
            text(ui, reason, 14.0);
            ui.add_space(4.0);
            button(ui, "Wake Up", true).clicked()
        }).inner
    });
    if wakes || ctx.input(|i| i.key_pressed(egui::Key::Enter)) { session.client.wake_up(); }
}
