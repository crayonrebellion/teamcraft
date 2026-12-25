//! The first screen: the name of the player, the saved worlds, and the games of the family.

use super::panels::right_row;
use super::*;
use crate::model::{Model, SavedWorld};
use crate::settings;
use egui::{Align2, Area, Id, Ui};
use glimmer_net::FoundGame;

struct NewWorld { name: String, seed: String, mode: Mode, is_peaceful: bool, keeps_items: bool }

enum Dialog { NewWorld(NewWorld), Join { game: Option<FoundGame>, address: String, code: String }, Trash(SavedWorld), Settings }

/// The condition of the first screen.
pub struct Menu { is_shared: bool, dialog: Option<Dialog>, wants_focus: bool, pub waiting: Option<Action> }

impl Default for Menu { fn default() -> Self { Self { is_shared: true, dialog: None, wants_focus: false, waiting: None } } }

/// The colors of the sky behind the menu, from the top to the bottom.
const SKY: [(f32, u32); 3] = [(0.0, 0x0D1B26), (0.55, 0x1D5058), (1.0, 0xC9793F)];

fn sky(ctx: &Context) {
    let (rect, mut mesh) = (ctx.content_rect(), egui::Mesh::default());
    for (i, (part, color)) in SKY.iter().enumerate() {
        let y = rect.min.y + rect.height() * part;
        for x in [rect.min.x, rect.max.x] { mesh.colored_vertex(egui::pos2(x, y), hex(*color)); }
        if i > 0 { let n = i as u32 * 2; mesh.add_triangle(n - 2, n - 1, n); mesh.add_triangle(n - 1, n, n + 1); }
    }
    ctx.layer_painter(egui::LayerId::background()).add(mesh);
}

impl Menu {
    fn open(&mut self, dialog: Dialog) { (self.dialog, self.wants_focus) = (Some(dialog), true); }

    /// Opens a panel for the self-test.
    pub fn show_new_world(&mut self) { self.open(Dialog::NewWorld(NewWorld { name: String::new(), seed: String::new(), mode: Mode::Survival, is_peaceful: false, keeps_items: true })); }

    pub fn show(&mut self, ctx: &Context, model: &mut Model) {
        sky(ctx);
        let screen = ctx.content_rect();
        let width = (screen.width() - 56.0).min(960.0);
        let height = (screen.height() - 290.0).clamp(150.0, 360.0);
        Area::new(Id::unique("menu")).anchor(Align2::CENTER_CENTER, Vec2::ZERO).fade_in(false).show(ctx, |ui| {
            ui.set_width(width);
            ui.vertical_centered(|ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                strong(ui, "Glimmerdeep", 60.0, AMBER);
                text(ui, "Dig, build, and bring the light back.", 16.0);
            });
            ui.add_space(12.0);
            self.profile(ui);
            ui.add_space(12.0);
            ui.add_enabled_ui(!model.is_busy(), |ui| ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 20.0;
                let side = (width - 20.0) / 2.0 - 46.0;
                panel_frame().show(ui, |ui| ui.vertical(|ui| {
                    ui.set_width(side);
                    self.worlds(ui, model, height);
                }));
                panel_frame().show(ui, |ui| ui.vertical(|ui| {
                    ui.set_width(side);
                    self.games(ui, model, height);
                }));
            }));
        });
        self.dialogs(ctx, model);
        if model.is_busy() { panel(ctx, "busy", |ui| strong(ui, "One moment", 18.0, MIST)); }
        if let Some(problem) = model.problem.clone() {
            let closes = dialog(ctx, "a problem", |ui| {
                ui.set_width(380.0);
                strong(ui, "A problem occurred", 18.0, MIST);
                text(ui, problem, 14.0);
                right_row(ui, |ui| button(ui, "OK", true).clicked())
            });
            if closes || ctx.input(|i| i.key_pressed(egui::Key::Enter)) { model.problem = None; }
        }
    }

    fn profile(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.add_space((ui.available_width() - 610.0).max(0.0) / 2.0);
            settings::change(|s| {
                field(ui, &mut s.player_name, "Your name", 220.0, 24, &mut false);
                ui.spacing_mut().item_spacing.x = 7.0;
                for i in 0..8 {
                    let (rect, response) = ui.allocate_exact_size(Vec2::splat(26.0), egui::Sense::click());
                    ui.painter().rect_filled(rect, 0.0, explorer(i));
                    if s.player_color == i { outline(ui.painter(), rect, 3.0, Color32::WHITE); }
                    if response.clicked() { s.player_color = i; }
                }
            });
            ui.add_space(7.0);
            if button(ui, "Settings", false).clicked() { self.open(Dialog::Settings); }
        });
    }

    fn worlds(&mut self, ui: &mut Ui, model: &mut Model, height: f32) {
        ui.horizontal(|ui| {
            strong(ui, "Your worlds", 18.0, MIST);
            right(ui, |ui| toggle(ui, &mut self.is_shared, "Family can join", false));
        });
        egui::ScrollArea::vertical().id_salt("worlds").auto_shrink(false).max_height(height - 100.0).show(ui, |ui| {
            if model.worlds.is_empty() { note(ui, "Make your first world."); }
            let mut wanted = None;
            for world in &model.worlds {
                row_frame().show(ui, |ui| ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        strong(ui, &world.name, 15.0, MIST);
                        let mode = if world.mode == Mode::Survival { "Survival" } else { "Creative" };
                        note(ui, format!("{mode}, {}", local_date(world.date)));
                    });
                    right(ui, |ui| {
                        if button(ui, "Play", false).clicked() { wanted = Some((world.clone(), true)); }
                        if button(ui, "Delete", false).clicked() { wanted = Some((world.clone(), false)); }
                    });
                }));
            }
            match wanted { Some((world, true)) => model.play(&world, self.is_shared), Some((world, false)) => self.open(Dialog::Trash(world)), None => {} }
        });
        if button(ui, "New World", true).clicked() { self.show_new_world(); }
    }

    fn games(&mut self, ui: &mut Ui, model: &mut Model, height: f32) {
        ui.horizontal(|ui| { ui.set_height(22.0); strong(ui, "Family games", 18.0, MIST); });
        egui::ScrollArea::vertical().id_salt("games").auto_shrink(false).max_height(height - 100.0).show(ui, |ui| {
            let games = model.games();
            if games.is_empty() { note(ui, "The game looks for worlds on your network."); }
            for game in games {
                row_frame().show(ui, |ui| ui.horizontal(|ui| {
                    strong(ui, &game.name, 15.0, MIST);
                    right(ui, |ui| if button(ui, "Join", false).clicked() { self.open(Dialog::Join { game: Some(game.clone()), address: String::new(), code: String::new() }); });
                }));
            }
        });
        if button(ui, "Enter an Address", false).clicked() { self.open(Dialog::Join { game: None, address: String::new(), code: String::new() }); }
    }

    fn dialogs(&mut self, ctx: &Context, model: &mut Model) {
        let Some(mut open) = self.dialog.take() else { return };
        let (mut closes, mut accepts) = (ctx.input(|i| i.key_pressed(egui::Key::Escape)) && self.waiting.is_none(), false);
        let focus = &mut self.wants_focus;
        let mut buttons = |ui: &mut Ui, name: &str, is_ready: bool| {
            ui.add_space(4.0);
            right_row(ui, |ui| {
                let accepts = button_if(ui, is_ready, name, true);
                closes |= button(ui, "Cancel", false).clicked();
                accepts
            })
        };
        match &mut open {
            Dialog::Settings => closes = panels::settings(ctx, &mut self.waiting) || closes,
            Dialog::Trash(world) => dialog(ctx, "trash", |ui| {
                ui.set_width(400.0);
                strong(ui, format!("Move {} to the trash?", world.name), 18.0, MIST);
                text(ui, "You can put the world back from the trash.", 14.0);
                accepts = buttons(ui, "Move to Trash", true);
            }),
            Dialog::NewWorld(new) => dialog(ctx, "new world", |ui| {
                ui.set_width(400.0);
                strong(ui, "New world", 23.0, MIST);
                let mut enter = field(ui, &mut new.name, "New World", 400.0, 40, focus);
                enter |= field(ui, &mut new.seed, "Seed (leave empty for a surprise)", 400.0, 40, &mut false);
                ui.horizontal(|ui| for (mode, name) in [(Mode::Survival, "Survival"), (Mode::Creative, "Creative")] { if button(ui, name, new.mode == mode).clicked() { new.mode = mode; } });
                if new.mode == Mode::Survival {
                    toggle(ui, &mut new.is_peaceful, "Peaceful, without creatures of the dark", true);
                    toggle(ui, &mut new.keeps_items, "Keep items after a rest", true);
                }
                accepts = buttons(ui, "Create", true) || enter;
            }),
            Dialog::Join { game, address, code } => dialog(ctx, "join", |ui| {
                ui.set_width(400.0);
                strong(ui, game.as_ref().map_or("Join a game".into(), |g| format!("Join {}", g.name)), 23.0, MIST);
                if game.is_none() { field(ui, address, "Address, for example 192.168.1.20:51234", 400.0, 60, focus); }
                let enter = field(ui, code, "Code (the host sees it after Esc)", 400.0, 12, focus);
                let is_ready = !code.trim().is_empty() && (game.is_some() || !address.trim().is_empty());
                accepts = buttons(ui, "Join", is_ready) || (enter && is_ready);
            }),
        }
        if !accepts { if !closes { self.dialog = Some(open); } return; }
        match open {
            Dialog::Trash(world) => model.move_to_trash(&world),
            Dialog::NewWorld(new) => model.create(&new.name, &new.seed, new.mode, new.is_peaceful, new.keeps_items, self.is_shared),
            Dialog::Join { game: Some(game), code, .. } => model.join(game.addresses, code.trim()),
            Dialog::Join { address, code, .. } => model.join_address(address.trim(), code.trim()),
            Dialog::Settings => {}
        }
    }
}

/// The date and the time in the time zone of the computer. Without a known time zone, it uses the world time (UTC).
fn local_date(date: std::time::SystemTime) -> String {
    use chrono::{DateTime, Local, Offset, TimeZone, Utc};
    let date = DateTime::<Utc>::from(date);
    // The usual conversion stops the game when the system gives no time zone. This one does not.
    let offset = Local.offset_from_local_datetime(&date.naive_utc()).earliest().unwrap_or_else(|| Utc.fix());
    date.with_timezone(&offset).format("%-d %b %H:%M").to_string()
}
