//! The first screen: the name of the player, the saved worlds, and the games of the family.

use super::panels::right_row;
use super::*;
use crate::model::{Model, SavedWorld};
use crate::settings;
use crate::update::{Step, Updates};
use egui::{Align2, Area, Id, Ui};
use teamcraft_net::FoundGame;

struct NewWorld { name: String, seed: String, mode: Mode, is_peaceful: bool, keeps_items: bool }

enum Dialog { NewWorld(NewWorld), Join { game: Option<FoundGame>, address: String, code: String }, Trash(SavedWorld), Settings }

/// The condition of the first screen.
pub struct Menu {
    is_shared: bool,
    dialog: Option<Dialog>,
    wants_focus: bool,
    pub options: options::Options,
    /// The player clicked Exit. The window ends the game.
    pub wants_exit: bool,
    /// The last picture had the message about a new version.
    shows_update: bool,
}

impl Default for Menu { fn default() -> Self { Self { is_shared: true, dialog: None, wants_focus: false, options: Default::default(), wants_exit: false, shows_update: false } } }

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

    /// Opens the settings for the self-test.
    pub fn show_settings(&mut self) { self.open(Dialog::Settings); }

    /// Opens a panel for the self-test.
    pub fn show_new_world(&mut self) { self.open(Dialog::NewWorld(NewWorld { name: String::new(), seed: String::new(), mode: Mode::Survival, is_peaceful: false, keeps_items: true })); }

    pub fn show(&mut self, ctx: &Context, model: &mut Model, updates: &Updates) {
        // The message about a new version waits until no other panel is open and nobody types.
        let is_free = self.dialog.is_none() && model.problem.is_none() && !model.is_busy() && !ctx.text_edit_focused();
        sky(ctx);
        let screen = ctx.content_rect();
        let width = (screen.width() - 56.0).min(960.0);
        let height = (screen.height() - 330.0).clamp(150.0, 360.0);
        Area::new(Id::unique("menu")).anchor(Align2::CENTER_CENTER, Vec2::ZERO).fade_in(false).show(ctx, |ui| {
            ui.set_width(width);
            ui.vertical_centered(|ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                strong(ui, "Teamcraft", 60.0, AMBER);
                text(ui, "Dig, build, and bring the light back.", 16.0);
            });
            ui.add_space(12.0);
            panel_frame().inner_margin(egui::Margin::symmetric(22, 14)).show(ui, |ui| self.profile(ui));
            ui.add_space(4.0);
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
        let step = if is_free { updates.step() } else { Step::None };
        let is_old = std::mem::replace(&mut self.shows_update, step != Step::None);
        if self.shows_update {
            // The key that closed a different panel must not close this message too.
            if is_old && step != Step::Installed && ctx.input(|i| i.key_pressed(egui::Key::Escape)) { updates.close(); }
            update(ctx, updates, step);
        }
    }

    fn profile(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.set_min_height(36.0);
            settings::change(|s| {
                strong(ui, "Your name", 14.0, MIST);
                field(ui, &mut s.player_name, "Write your name", 220.0, 24, &mut false);
                ui.add_space(16.0);
                strong(ui, "Your color", 14.0, MIST);
                ui.spacing_mut().item_spacing.x = 7.0;
                for i in 0..8 {
                    let (rect, response) = ui.allocate_exact_size(Vec2::splat(26.0), egui::Sense::click());
                    ui.painter().rect_filled(rect, 0.0, explorer(i));
                    if s.player_color == i { outline(ui.painter(), rect, 3.0, Color32::WHITE); }
                    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, s.player_color == i, format!("Color {}", i + 1)));
                    if response.clicked() { s.player_color = i; }
                }
            });
            right(ui, |ui| {
                // The first button is at the right end.
                self.wants_exit |= button(ui, "Exit", false).clicked();
                if button(ui, "Settings", false).clicked() { self.open(Dialog::Settings); }
            });
        });
    }

    fn worlds(&mut self, ui: &mut Ui, model: &mut Model, height: f32) {
        ui.horizontal(|ui| {
            strong(ui, "Your worlds", 18.0, MIST);
            right(ui, |ui| toggle(ui, &mut self.is_shared, "Family can join", false));
        });
        egui::ScrollArea::vertical().id_salt("worlds").auto_shrink(false).max_height(height - 100.0).show(ui, |ui| {
            if model.worlds.is_empty() { empty(ui, "No saved worlds", "Click New World to make your first world."); }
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
                        if button(ui, "Play", true).clicked() { wanted = Some((world.clone(), true)); }
                        if quiet_button(ui, "Delete").clicked() { wanted = Some((world.clone(), false)); }
                    });
                }));
            }
            match wanted { Some((world, true)) => model.play(&world, self.is_shared), Some((world, false)) => self.open(Dialog::Trash(world)), None => {} }
        });
        if button(ui, "New World", model.worlds.is_empty()).clicked() { self.show_new_world(); }
    }

    fn games(&mut self, ui: &mut Ui, model: &mut Model, height: f32) {
        ui.horizontal(|ui| { ui.set_height(22.0); strong(ui, "Family games", 18.0, MIST); });
        egui::ScrollArea::vertical().id_salt("games").auto_shrink(false).max_height(height - 100.0).show(ui, |ui| {
            let games = model.games();
            if games.is_empty() { empty(ui, "No open worlds now", "A world shows here when a player on your network opens it."); }
            for game in games {
                row_frame().show(ui, |ui| ui.horizontal(|ui| {
                    strong(ui, &game.name, 15.0, MIST);
                    right(ui, |ui| if button(ui, "Join", true).clicked() { self.open(Dialog::Join { game: Some(game.clone()), address: String::new(), code: String::new() }); });
                }));
            }
        });
        if button(ui, "Enter an Address", false).clicked() { self.open(Dialog::Join { game: None, address: String::new(), code: String::new() }); }
    }

    fn dialogs(&mut self, ctx: &Context, model: &mut Model) {
        let Some(mut open) = self.dialog.take() else { return };
        let (mut closes, mut accepts) = (ctx.input(|i| i.key_pressed(egui::Key::Escape)) && self.options.waiting.is_none(), false);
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
            Dialog::Settings => closes = options::show(ctx, &mut self.options) || closes,
            Dialog::Trash(world) => dialog(ctx, "trash", |ui| {
                ui.set_width(400.0);
                strong(ui, format!("Move {} to the trash?", world.name), 18.0, MIST);
                text(ui, "You can put the world back from the trash.", 14.0);
                accepts = buttons(ui, "Move to Trash", true);
            }),
            Dialog::NewWorld(new) => dialog(ctx, "new world", |ui| {
                ui.set_width(460.0);
                strong(ui, "New world", 23.0, MIST);
                ui.add_space(2.0);
                note(ui, "Name of the world");
                let mut enter = field(ui, &mut new.name, "New World", 460.0, 40, focus);
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;
                    for (mode, name, about) in [(Mode::Survival, "Survival", "Find food, make tools, and be safe at night."), (Mode::Creative, "Creative", "Build with all blocks, and fly.")] {
                        if mode_card(ui, name, about, new.mode == mode) { new.mode = mode; }
                    }
                });
                // The dialog keeps its size when the player selects the other mode.
                ui.add_enabled_ui(new.mode == Mode::Survival, |ui| {
                    options::switch(ui, "Peaceful", "The creatures of the dark do not come out.", &mut new.is_peaceful);
                    options::switch(ui, "Keep items after a rest", "You do not lose your items when your health is empty.", &mut new.keeps_items);
                });
                ui.add_space(4.0);
                note(ui, "Seed. The same seed always makes the same world.");
                enter |= field(ui, &mut new.seed, "Leave this empty for a surprise", 460.0, 40, &mut false);
                accepts = buttons(ui, "Create", true) || enter;
            }),
            Dialog::Join { game, address, code } => dialog(ctx, "join", |ui| {
                ui.set_width(400.0);
                strong(ui, game.as_ref().map_or("Join a game".into(), |g| format!("Join {}", g.name)), 23.0, MIST);
                if game.is_none() {
                    note(ui, "Address of the world");
                    field(ui, address, "For example 192.168.1.20:51234", 400.0, 60, focus);
                }
                note(ui, "Family code. The player who opened the world sees it after they press Escape.");
                let enter = field(ui, code, "Code", 400.0, 12, focus);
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

/// The message about a new version of the game. Only a click starts the update.
fn update(ctx: &Context, updates: &Updates, step: Step) {
    let present = env!("CARGO_PKG_VERSION");
    dialog(ctx, "update", |ui| {
        ui.set_width(460.0);
        match step {
            Step::None => {}
            Step::Ready(release) => {
                strong(ui, format!("{} {} is here", crate::NAME, release.version), 23.0, MIST);
                let can_install = updates.can_install();
                text(ui, format!("You have version {present}. {}", if can_install { "The update keeps your worlds and your settings." } else { "Get the new one from our page." }), 14.0);
                note(ui, "All players in one game need the same version.");
                ui.add_space(4.0);
                right_row(ui, |ui| {
                    if button(ui, if can_install { "Update" } else { "Open the Page" }, true).clicked() { if can_install { updates.install(); } else { updates.open_page(); } }
                    if button(ui, "Later", false).clicked() { updates.close(); }
                    if quiet_button(ui, "Skip this version").clicked() {
                        settings::change(|s| s.skipped_version = Some(release.version));
                        updates.close();
                    }
                });
            }
            Step::Loading(part) => {
                strong(ui, "The new version is on its way", 23.0, MIST);
                text(ui, "The game starts again when it is ready.", 14.0);
                let (bar, _) = ui.allocate_exact_size(egui::vec2(460.0, 14.0), egui::Sense::hover());
                meter(ui.painter(), bar, part, AMBER);
                ui.add_space(4.0);
                right_row(ui, |ui| if button(ui, "Stop", false).clicked() { updates.close(); });
            }
            Step::Installed => {
                strong(ui, "The new version is ready", 23.0, MIST);
                text(ui, "The game starts again now.", 14.0);
            }
            Step::Failed(problem) => {
                strong(ui, "The update did not work", 23.0, MIST);
                text(ui, problem, 14.0);
                ui.add_space(4.0);
                right_row(ui, |ui| {
                    if button(ui, "Open the Page", true).clicked() { updates.open_page(); }
                    if button(ui, "Later", false).clicked() { updates.close(); }
                });
            }
        }
    });
}

/// The text for a list without rows.
fn empty(ui: &mut Ui, title: &str, about: &str) {
    ui.vertical_centered(|ui| {
        ui.add_space((ui.available_height() / 2.0 - 34.0).max(0.0));
        strong(ui, title, 15.0, MIST.gamma_multiply(0.85));
        note(ui, about);
    });
}

/// One of the two kinds of a new world. Returns true after a click.
fn mode_card(ui: &mut Ui, name: &str, about: &str, is_on: bool) -> bool {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(224.0, 62.0), egui::Sense::click());
    ui.painter().rect_filled(rect, 3.0, if is_on { AMBER.gamma_multiply(0.16) } else { MIST.gamma_multiply(if response.hovered() { 0.18 } else { 0.07 }) });
    if is_on { outline(ui.painter(), rect, 2.0, AMBER); }
    ui.painter().text(rect.min + egui::vec2(12.0, 10.0), Align2::LEFT_TOP, name, bold(14.0), if is_on { AMBER } else { MIST });
    let about = ui.painter().layout(about.into(), plain(11.5), MIST.gamma_multiply(0.8), 204.0);
    ui.painter().galley(rect.min + egui::vec2(12.0, 30.0), about, MIST);
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, is_on, name));
    response.clicked()
}

/// The date and the time in the time zone of the computer. Without a known time zone, it uses the world time (UTC).
fn local_date(date: std::time::SystemTime) -> String {
    use chrono::{DateTime, Local, Offset, TimeZone, Utc};
    let date = DateTime::<Utc>::from(date);
    // The usual conversion stops the game when the system gives no time zone. This one does not.
    let offset = Local.offset_from_local_datetime(&date.naive_utc()).earliest().unwrap_or_else(|| Utc.fix());
    date.with_timezone(&offset).format("%-d %b %H:%M").to_string()
}
