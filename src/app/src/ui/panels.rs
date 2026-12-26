//! The other panels: the pause, the settings, the runes, the trade, and the names of the pets.

use super::*;
use crate::session::{Hosting, cell};
use crate::settings;
use egui::{Grid, RichText, Ui, vec2};
use glimmer_render::paint::Style;

/// The addresses of this computer on the home network.
fn local_addresses() -> Vec<String> {
    let all = if_addrs::get_if_addrs().unwrap_or_default();
    all.iter().filter(|i| !i.is_loopback() && !i.is_link_local()).filter_map(|i| match i.ip() { std::net::IpAddr::V4(ip) if ip.is_private() => Some(ip.to_string()), _ => None }).collect()
}

/// Returns true when the player leaves the world.
pub fn pause(ctx: &Context, session: &mut Session, panels: &mut Panels) -> bool {
    let (mut leaves, mut next) = (false, None);
    panel(ctx, "pause", |ui| {
        ui.vertical_centered(|ui| {
            ui.set_width(if session.hosting.is_some() { 700.0 } else { 440.0 });
            strong(ui, "Rest stop", 28.0, MIST);
            if let Some(hosting) = session.hosting.as_ref().filter(|h| h.listener.is_some()) {
                note(ui, "Family code");
                ui.add(egui::Label::new(RichText::new(&hosting.code).font(bold(44.0)).color(AMBER)).selectable(true));
                for address in local_addresses() { ui.add(egui::Label::new(RichText::new(format!("{address}:{}", hosting.port)).font(plain(14.0))).selectable(true)); }
            }
            ui.add_space(4.0);
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 28.0;
                ui.vertical(|ui| {
                    ui.set_width(400.0);
                    keys(ui, session.client.is_creative);
                });
                if let Some(hosting) = &session.hosting {
                    ui.vertical(|ui| {
                        ui.set_width(270.0);
                        host_options(ui, hosting, cell(session.body.position), session.client.is_creative, &mut panels.rules);
                    });
                }
            });
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.add_space((ui.available_width() - 380.0) / 2.0);
                leaves = button(ui, "Leave the World", false).clicked();
                if button(ui, "Settings", false).clicked() { next = Some(Panel::Settings); }
                if button(ui, "Continue", true).clicked() { next = Some(Panel::None); }
            });
            note(ui, format!("{} frames each second", session.frames_per_second));
            for line in &panels.speed { note(ui, line); }
        });
    });
    if let Some(next) = next { session.open(next); }
    leaves
}

fn keys(ui: &mut Ui, is_creative: bool) {
    let key = settings::key;
    let mut rows = vec![
        (format!("{} {} {} {}", key(Action::Forward), key(Action::Left), key(Action::Back), key(Action::Right)), "Move"),
        (key(Action::Jump), "Jump or rise"),
        (key(Action::Sneak), "Sneak, sink, get off, or put the cat down"),
        (format!("{}, or {} two times", key(Action::Run), key(Action::Forward)), "Run"),
    ];
    if is_creative { rows.push((format!("{}, or {} two times", key(Action::Fly), key(Action::Jump)), "Fly")); }
    rows.extend([
        ("Left button".into(), "Dig, attack, or use the breath of a dragon"),
        ("Right button".into(), "Build, use, feed, ride, trade, or wear armor"),
        (key(Action::Inventory), if is_creative { "Blocks" } else { "Satchel" }),
        (key(Action::Map), "Map"),
        (key(Action::Chat), "Chat"),
    ]);
    if !is_creative { rows.push((key(Action::Drop), "Throw one item")); }
    Grid::new("keys").num_columns(2).spacing(vec2(16.0, 4.0)).show(ui, |ui| {
        for (key, action) in rows {
            strong(ui, key, 13.0, AMBER);
            text(ui, action, 13.0);
            ui.end_row();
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

/// One of two choices in a row. The present choice has the main color.
fn choice(ui: &mut Ui, name: &str, is_chosen: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(132.0, 27.0), egui::Sense::click());
    ui.painter().rect_filled(rect, 3.0, if is_chosen { AMBER } else { MIST.gamma_multiply(if response.hovered() { 0.22 } else { 0.12 }) });
    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, name, bold(13.0), if is_chosen { NIGHT } else { MIST });
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, ui.is_enabled(), is_chosen, name));
    response
}

/// The settings of this computer: sound, view, mouse, and keys. Returns true when the player closes the panel.
pub fn settings(ctx: &Context, waiting: &mut Option<Action>) -> bool {
    let mut closes = false;
    dialog(ctx, "settings", |ui| {
        ui.set_width(590.0);
        strong(ui, "Settings", 23.0, MIST);
        settings::change(|s| {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 30.0;
                ui.vertical(|ui| {
                    ui.set_width(270.0);
                    for (name, value, low, high) in [("Sounds", &mut s.sound_volume, 0.0, 1.0), ("Music", &mut s.music_volume, 0.0, 1.0), ("Mouse speed", &mut s.look_speed, 0.3, 2.5)] {
                        text(ui, name, 14.0);
                        slider(ui, value, low, high, None);
                    }
                    toggle(ui, &mut s.is_look_reversed, "Reverse up and down", true);
                    toggle(ui, &mut s.shows_guide, "Show the guide", true);
                    toggle(ui, &mut s.is_full_screen, "Full screen", true);
                    text(ui, "Look of the world", 14.0);
                    for pair in Style::ALL.chunks(2) {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            for style in pair { if choice(ui, style.name(), s.style() == *style).clicked() { s.look = *style as usize; } }
                        });
                    }
                    text(ui, format!("View distance: {} blocks", s.view_columns * 32), 14.0);
                    let mut columns = s.view_columns as f64;
                    slider(ui, &mut columns, 4.0, 8.0, Some(1.0));
                    s.view_columns = columns as i32;
                    note(ui, "Select a smaller distance on a slow computer.");
                    note(ui, "Controller: the left stick moves, the right stick turns. The triggers dig and build. A jumps, X opens the satchel, and Y opens the map.");
                });
                ui.vertical(|ui| {
                    ui.set_width(285.0);
                    ui.spacing_mut().item_spacing.y = 5.0;
                    for action in Action::ALL {
                        ui.horizontal(|ui| {
                            text(ui, action.name(), 13.0);
                            right(ui, |ui| {
                                let (rect, response) = ui.allocate_exact_size(vec2(112.0, 25.0), egui::Sense::click());
                                let is_waiting = *waiting == Some(action);
                                ui.painter().rect_filled(rect, 3.0, if is_waiting { AMBER.gamma_multiply(0.4) } else { MIST.gamma_multiply(if response.hovered() { 0.22 } else { 0.12 }) });
                                ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, if is_waiting { "Press a key" } else { s.key(action) }, bold(13.0), MIST);
                                if response.clicked() { *waiting = Some(action); }
                            });
                        });
                    }
                });
            });
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if button(ui, "Usual Keys", false).clicked() { s.reset_keys(); }
                right(ui, |ui| closes = button(ui, "Done", true).clicked());
            });
        });
    });
    if closes { *waiting = None; }
    closes
}

/// The rune table: the player selects a tool and then a rune.
pub fn runes(ctx: &Context, session: &mut Session, panels: &mut Panels, pictures: &mut Pictures) {
    let mut chosen = None;
    panel(ctx, "runes", |ui| {
        ui.set_width(520.0);
        ui.horizontal(|ui| {
            strong(ui, "Rune table", 23.0, MIST);
            right(ui, |ui| strong(ui, format!("{} glimmer", session.client.glimmer), 14.0, BLUE));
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
}

/// The offers of a villager: items for items.
pub fn trade(ctx: &Context, session: &mut Session, panels: &mut Panels, pictures: &mut Pictures) {
    let Some((villager, job)) = session.trader else { return };
    let mut chosen = None;
    panel(ctx, "trade", |ui| {
        ui.set_width(520.0);
        strong(ui, job.name(), 23.0, MIST);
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
                strong(ui, offer.recipe.result.item.name(), 14.0, MIST);
                right(ui, |ui| if named_button_if(ui, is_ready, "Trade", is_ready, &format!("Trade for {}", offer.recipe.result.item.name())) { chosen = Some(offer); });
            }));
        }
        note(ui, if session.client.is_creative { "You can trade in a survival world.".into() } else { format!("You give the items on the left, and you get the item on the right. The offers change every {} days.", Trade::PERIOD) });
    });
    if let Some(offer) = chosen {
        session.play(glimmer_audio::Sound::Make, 0.6);
        session.client.trade(villager, offer);
    }
}

/// The name of a pet in a creative world.
pub fn pet_name(ctx: &Context, session: &mut Session, panels: &mut Panels) {
    let (mut closes, mut gives) = (false, false);
    panel(ctx, "pet name", |ui| {
        ui.set_width(360.0);
        strong(ui, "Name of your pet", 23.0, MIST);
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
