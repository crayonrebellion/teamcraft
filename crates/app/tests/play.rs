//! These tests play the game with keys, mouse buttons, and clicks on the panels. They need no window and no graphics device.

use egui::{Context, Event, Modifiers, PointerButton, Pos2, RawInput, Rect, vec2};
use glam::{DVec3, IVec3};
use teamcraft_rules::*;
use teamcraft_net::*;
use teamcraft::model::Model;
use teamcraft::session::{LEFT, MIDDLE, Panel, RIGHT, Session};
use teamcraft::settings::{self, Action};
use teamcraft::ui::{self, Panels, Pictures};
use std::time::{Duration, Instant};
use winit::keyboard::KeyCode;

struct Play { model: Model, ctx: Context, panels: Panels, pictures: Pictures, start: Instant, events: Vec<Event>, nodes: Vec<(String, Rect)>, leaves: bool, _folder: tempfile::TempDir }

const SIZE: egui::Vec2 = vec2(1280.0, 760.0);

impl Play {
    /// Opens a world, and puts the player on a flat place high in the air.
    fn new(mode: Mode) -> Self {
        let folder = tempfile::tempdir().unwrap();
        settings::set_folder(std::env::temp_dir().join(format!("teamcraft-test-{}", std::process::id())));
        let ctx = Context::default();
        ui::prepare(&ctx);
        ctx.enable_accesskit();
        // A slow computer needs more than a second for one picture. The usual limit then ignores the click.
        ctx.options_mut(|o| o.input_options.max_click_duration = f64::INFINITY);
        let mut model = Model::default();
        let world = WorldSettings { is_peaceful: true, ..WorldSettings::new("Test", 2026, mode) };
        model.open(world, folder.path().join("test.teamcraft"), None, None);
        let mut play = Self { model, ctx, panels: Panels::default(), pictures: Pictures::default(), start: Instant::now(), events: vec![], nodes: vec![], leaves: false, _folder: folder };
        play.wait_for("the world", |s| s.ready_part >= 1.0);
        let feet = BlockPosition::at(play.session().body.position);
        let floor = BlockPosition::new(feet.x, 150, feet.z);
        play.host(|host| {
            host.set_time(0.4);
            for x in -6..=6 { for z in -6..=6 { for y in -1..=0 { assert!(host.edit(BlockKind::Stone, floor + IVec3::new(x, y, z))); } } }
        });
        play.run(0.3);
        let number = play.session().client.number;
        play.host(|host| host.move_player(number, floor.floor_center() + DVec3::Y));
        play.wait_for("the flat place", |s| s.body.position.y > 150.0 && s.body.is_on_ground);
        play
    }

    fn session(&mut self) -> &mut Session { self.model.session.as_mut().expect("There is no game.") }
    fn host<R>(&mut self, work: impl FnOnce(&mut GameHost) -> R) -> R { work(&mut self.session().hosting.as_ref().unwrap().host.lock()) }

    /// Makes one picture without a graphics device.
    fn frame(&mut self) {
        std::thread::sleep(Duration::from_millis(8));
        self.model.update();
        let now = self.start.elapsed().as_secs_f64() + 10.0;
        let Some(session) = &mut self.model.session else { return };
        session.advance(now, 1.7);
        session.figures(0.008);
        session.meshes.clear();
        let input = RawInput { time: Some(now), screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SIZE)), events: std::mem::take(&mut self.events), focused: true, ..Default::default() };
        let mut output = self.ctx.run_pass(input, |ctx| self.leaves |= ui::game(ctx, session, &mut self.panels, &mut self.pictures));
        output.textures_delta.clear();
        self.nodes = output.platform_output.accesskit_update.map_or(vec![], |update| update.nodes.iter().filter_map(|(_, node)| {
            let (label, b) = (node.label()?.to_string(), node.bounds()?);
            Some((label, Rect::from_min_max(egui::pos2(b.x0 as f32, b.y0 as f32), egui::pos2(b.x1 as f32, b.y1 as f32))))
        }).collect());
    }

    fn run(&mut self, seconds: f64) {
        let start = Instant::now();
        while start.elapsed().as_secs_f64() < seconds { self.frame(); }
    }

    fn wait_for(&mut self, name: &str, is_ready: impl Fn(&Session) -> bool) {
        let start = Instant::now();
        while !self.model.session.as_ref().is_some_and(&is_ready) {
            // A busy computer or Wine needs much more time.
            assert!(start.elapsed().as_secs_f64() < 120.0, "The test did not get {name}. {:?}", self.model.problem);
            self.frame();
        }
    }

    /// The list of recipes changes when the block arrives, so the test must not click before that.
    fn wait_for_block(&mut self, kind: BlockKind, place: BlockPosition) {
        self.wait_for("the block", |s| s.client.at(place).is_some_and(|block| block.kind() == kind));
    }

    fn look_at(&mut self, place: DVec3) {
        let s = self.session();
        let offset = place - s.body.eye();
        (s.yaw, s.pitch) = (offset.x.atan2(-offset.z) as f32, offset.y.atan2(offset.x.hypot(offset.z)) as f32);
    }

    fn press(&mut self, button: usize, seconds: f64) {
        self.run(0.05);
        self.session().button_down(button);
        self.run(seconds);
        self.session().button_up(button);
        self.run(0.25);
    }

    fn tap(&mut self, key: KeyCode) {
        self.session().key_down(key);
        self.frame();
        self.session().key_up(key);
        self.frame();
    }

    /// Finds a control by its name.
    fn control(&self, name: &str) -> Pos2 {
        self.nodes.iter().find(|n| n.0 == name).unwrap_or_else(|| panic!("There is no {name} in {:?}", self.nodes.iter().map(|n| &n.0).collect::<Vec<_>>())).1.center()
    }

    fn pointer(&mut self, place: Pos2, pressed: bool) {
        self.events.extend([Event::PointerMoved(place), Event::PointerButton { pos: place, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE }]);
        self.frame();
    }

    fn click(&mut self, name: &str) {
        self.frame();
        let place = self.control(name);
        self.pointer(place, true);
        self.pointer(place, false);
        self.frame();
    }

    fn drag(&mut self, from: Pos2, to: Pos2) {
        self.pointer(from, true);
        for part in 1..=5 {
            self.events.push(Event::PointerMoved(from + (to - from) * part as f32 / 5.0));
            self.frame();
        }
        self.pointer(to, false);
        self.run(0.3);
    }

    fn give(&mut self, thing: Thing, count: u16) {
        let number = self.session().client.number;
        self.host(|host| host.give(ItemStack::new(thing.into(), count), number));
        self.wait_for("the item", |s| s.client.satchel.slots().iter().flatten().any(|i| i.item == Item::thing(thing)));
    }

    /// Selects the place of an item in the bar.
    fn hold(&mut self, thing: Thing) {
        let slot = (0..8).find(|i| self.session().bar(*i).is_some_and(|s| s.item == Item::thing(thing))).expect("The item is not in the bar.");
        self.session().select(slot);
        self.run(0.15);
    }

    /// The place of a block near the feet.
    fn near(&mut self, x: i32, y: i32, z: i32) -> BlockPosition { BlockPosition::at(self.session().body.position) + IVec3::new(x, y, z) }
    fn block(&mut self, p: BlockPosition) -> BlockKind { self.session().client.at(p).unwrap().kind() }

    fn add(&mut self, kind: AnimalKind, breed: u8) -> u32 {
        let place = self.session().body.position + DVec3::new(0.0, 0.1, -2.5);
        let id = self.host(|host| host.add_animal(kind, place, false, breed));
        self.run(0.4);
        id
    }

    fn look(&mut self, id: u32) -> AnimalLook { AnimalLook::from_detail(self.session().client.entities[&id].state.detail) }

    /// Looks at an animal, and presses a mouse button one time.
    fn click_animal(&mut self, id: u32, button: usize) {
        let place = self.session().client.entities[&id].state.position + DVec3::Y * 0.6;
        self.look_at(place);
        self.press(button, 0.08);
        self.run(0.3);
    }
}

#[test]
fn a_creative_player_digs_builds_and_flies() {
    let mut play = Play::new(Mode::Creative);
    let place = play.near(0, -1, -2);
    play.look_at(place.center() + DVec3::Y * 0.5);
    play.press(LEFT, 0.1);
    assert_eq!(play.block(place), BlockKind::Air);
    // The wall of the hole gets a new block.
    let next = play.near(0, -1, -1);
    play.look_at(next.center() + DVec3::Y * 0.5);
    play.press(RIGHT, 0.05);
    assert_eq!(play.block(play.model.session.as_ref().map(|s| BlockPosition::at(s.body.position) + IVec3::new(0, 0, -1)).unwrap()), BlockKind::StoneBrick);
    play.session().press(Action::Fly);
    assert!(play.session().body.is_flying);
    play.session().press(Action::Jump);
    play.run(0.5);
    play.session().release(Action::Jump);
    let height = play.session().body.position.y;
    assert!(height > 151.5, "The height is {height}.");
    // The player lands first, because the height of the flight is not the same on a slow computer.
    play.session().press(Action::Fly);
    play.wait_for("the ground", |s| s.body.is_on_ground);
    // The middle button selects the block that the player sees.
    let floor = play.near(2, -1, 0);
    play.look_at(floor.center());
    play.press(MIDDLE, 0.05);
    assert_eq!(play.session().held().unwrap().item, Item::block(BlockKind::Stone));
}

#[test]
fn a_survival_player_digs_and_gets_the_block() {
    let mut play = Play::new(Mode::Survival);
    let place = play.near(1, -1, -1);
    play.give(Thing::StonePick, 1);
    play.hold(Thing::StonePick);
    play.look_at(place.center() + DVec3::Y * 0.5);
    play.session().button_down(LEFT);
    play.run(0.2);
    let progress = play.session().dig_progress;
    assert!(progress > 0.0 && progress < 1.0, "The progress is {progress}.");
    play.wait_for("the hole", |s| s.client.at(place).unwrap().is_air());
    play.session().button_up(LEFT);
    let number = play.session().client.number;
    play.host(|host| host.move_player(number, place.floor_center()));
    play.wait_for("the stone", |s| s.client.satchel.slots().iter().flatten().any(|i| i.item.as_block().is_some()));
}

#[test]
fn a_double_press_makes_the_player_run() {
    let mut play = Play::new(Mode::Creative);
    let speed = |play: &mut Play, presses: usize| {
        play.session().yaw = 0.0;
        let middle = play.near(0, 0, 0).floor_center();
        play.session().body.place(middle);
        for _ in 1..presses { play.session().press(Action::Forward); play.frame(); play.session().release(Action::Forward); play.frame(); }
        play.session().press(Action::Forward);
        play.run(0.5);
        let speed = play.session().ground_speed();
        play.session().release(Action::Forward);
        play.run(0.6);
        play.session().yaw = std::f32::consts::PI;
        speed
    };
    let (walk, run) = (speed(&mut play, 1), speed(&mut play, 2));
    assert!(walk > 3.0 && run > walk * 1.2, "The speeds are {walk} and {run}.");
}

#[test]
fn a_player_tames_a_wolf_and_gives_commands() {
    let mut play = Play::new(Mode::Survival);
    play.give(Thing::Bone, 12);
    play.give(Thing::Stick, 1);
    let wolf = play.add(AnimalKind::Wolf, 0);
    play.hold(Thing::Bone);
    for _ in 0..12 { if !play.look(wolf).is_tame { play.click_animal(wolf, RIGHT); } }
    assert!(play.look(wolf).is_tame);
    assert!(play.session().target.is_some());
    play.hold(Thing::Stick);
    let (breed, stays) = (play.look(wolf).breed, play.look(wolf).is_sitting);
    play.click_animal(wolf, LEFT);
    assert_ne!(play.look(wolf).breed, breed);
    let slot = (0..8).find(|i| play.model.session.as_ref().unwrap().bar(*i).is_none()).unwrap();
    play.session().select(slot);
    play.run(0.2);
    play.click_animal(wolf, RIGHT);
    assert_ne!(play.look(wolf).is_sitting, stays);
}

#[test]
fn a_player_rides_a_horse() {
    let mut play = Play::new(Mode::Survival);
    play.give(Thing::Apple, 12);
    let horse = play.add(AnimalKind::Horse, 0);
    play.hold(Thing::Apple);
    for _ in 0..12 { if !play.look(horse).is_tame { play.click_animal(horse, RIGHT); } }
    assert!(play.look(horse).is_tame);
    play.session().select(5);
    play.run(0.2);
    play.click_animal(horse, RIGHT);
    assert_eq!(play.session().client.horse(), Some(horse));
    assert_eq!(play.session().mount, Some(AnimalKind::Horse));
    assert!(play.session().body.extra_height > 0.5);
    let sneak = settings::read(|s| s.keys[&Action::Sneak].code);
    play.tap(sneak);
    play.wait_for("the ground", |s| s.client.horse().is_none());
}

#[test]
fn a_player_trades_and_the_panel_closes() {
    let mut play = Play::new(Mode::Survival);
    let villager = play.add(AnimalKind::Villager, 1);
    play.click_animal(villager, RIGHT);
    assert_eq!(play.session().panel, Panel::Trade);
    play.wait_for("the offers", |s| !s.offers().is_empty());
    let offer = play.session().offers()[0];
    let number = play.session().client.number;
    for part in &offer.recipe.ingredients { let stack = ItemStack::new(part.options[0], part.count); play.host(|host| host.give(stack, number)); }
    play.run(0.4);
    play.click(&format!("Trade for {}", offer.recipe.result.item.full_name()));
    play.wait_for("the item of the villager", |s| s.client.satchel.slots().iter().flatten().any(|i| i.item == offer.recipe.result.item));
    play.host(|host| host.remove_for_test(villager));
    play.run(0.5);
    assert_eq!(play.session().panel, Panel::None);
}

#[test]
fn a_player_sits_and_stands_up() {
    let mut play = Play::new(Mode::Creative);
    let seat = play.near(0, 0, -2);
    play.host(|host| host.edit(BlockKind::Sofa, seat));
    play.run(0.3);
    play.look_at(seat.center());
    play.press(RIGHT, 0.05);
    assert_eq!(play.session().seat, Some(seat));
    play.session().press(Action::Forward);
    play.run(0.1);
    assert_eq!(play.session().seat, None);
}

#[test]
fn a_player_moves_items_with_the_mouse() {
    let mut play = Play::new(Mode::Survival);
    play.give(Thing::Apple, 5);
    play.give(Thing::CopperHelmet, 1);
    play.tap(KeyCode::KeyE);
    assert_eq!(play.session().panel, Panel::Satchel);
    play.run(0.1);
    let (apples, helmet) = (play.control("5 Apple"), play.control("Helmet"));
    let from = play.control("1 Copper Helmet");
    play.drag(from, helmet);
    assert_eq!(play.session().client.armor.get(0).unwrap().item, Item::thing(Thing::CopperHelmet));
    // The apples go two places to the right.
    play.drag(apples, apples + vec2(108.0, 0.0));
    assert_eq!(play.session().client.satchel.get(2).unwrap().count, 5);
    play.tap(KeyCode::KeyE);
    assert_eq!(play.session().panel, Panel::None);
}

#[test]
fn a_player_makes_an_item_and_writes_a_name() {
    let mut play = Play::new(Mode::Survival);
    let (number, bench) = (play.session().client.number, play.near(2, 0, 0));
    play.host(|host| { host.edit(BlockKind::Workbench, bench); host.give(ItemStack::new(BlockKind::AmberPlanks.into(), 2), number); });
    play.wait_for_block(BlockKind::Workbench, bench);
    play.give(Thing::NameTag, 1);
    play.tap(KeyCode::KeyE);
    play.run(0.5);
    play.click("Ready now");
    play.run(0.1);
    play.click("Recipe Stick");
    play.click("Make Stick");
    play.wait_for("the stick", |s| s.client.satchel.slots().iter().flatten().any(|i| i.item == Item::thing(Thing::Stick)));
    play.frame();
    let (from, to) = (play.control("1 Name Tag"), play.control("Tag"));
    play.drag(from, to);
    play.run(0.1);
    play.events.push(Event::Text("Biscuit".into()));
    play.frame();
    play.click("Write Name");
    play.wait_for("the name", |s| s.client.satchel.slots().iter().flatten().any(|i| i.label() == Some("Biscuit")));
}

#[test]
fn a_player_clicks_an_item_to_see_its_materials() {
    let mut play = Play::new(Mode::Survival);
    let (number, bench) = (play.session().client.number, play.near(2, 0, 0));
    play.host(|host| host.edit(BlockKind::Workbench, bench));
    play.wait_for_block(BlockKind::Workbench, bench);
    play.tap(KeyCode::KeyE);
    play.run(0.5);
    play.click("Tools");
    play.click("Recipe Wood Pick");
    // The planks have their own recipe, and the wood for them comes from a tree.
    play.click("Material Any Planks");
    play.click("Material Amberwood Log");
    play.click("Back to Amberwood Planks");
    play.click("Back to Wood Pick");
    play.click("Remember on the screen");
    let pick = Item::thing(Thing::WoodPick);
    assert_eq!(play.session().wish, Some(pick));
    play.tap(KeyCode::KeyE);
    play.run(0.1);
    // The list stays on the screen until the player makes the item.
    play.host(|host| for stack in [ItemStack::of(BlockKind::AmberPlanks, 3), ItemStack::of(Thing::Stick, 2), ItemStack::of(Thing::Cord, 1)] { host.give(stack, number); });
    play.wait_for("the materials", |s| s.client.satchel.can_make(advice::recipe(Item::thing(Thing::WoodPick)).unwrap()));
    play.tap(KeyCode::KeyE);
    play.run(0.5);
    play.click("Make Wood Pick");
    play.wait_for("the pick", |s| s.client.satchel.count(Thing::WoodPick) == 1);
    assert_eq!(play.session().wish, None);
}

#[test]
fn a_player_marks_a_place_on_the_map() {
    let mut play = Play::new(Mode::Survival);
    play.tap(KeyCode::KeyJ);
    play.run(0.3);
    play.click("Mark this place");
    play.run(0.1);
    play.events.push(Event::Text("Home".into()));
    play.frame();
    play.click("Symbol House");
    play.click("Save Waypoint");
    play.wait_for("the waypoint", |s| s.client.waypoints.len() == 1);
    let home = play.session().client.waypoints[0].clone();
    assert_eq!((home.name.as_str(), home.symbol, home.position), ("Home", 1, BlockPosition::at(play.session().body.position)));
    // A right click on the map makes a waypoint at that place.
    let place = play.control("Map picture") + vec2(-200.0, 100.0);
    for is_down in [true, false] {
        play.events.extend([Event::PointerMoved(place), Event::PointerButton { pos: place, button: egui::PointerButton::Secondary, pressed: is_down, modifiers: Default::default() }]);
        play.frame();
    }
    play.run(0.1);
    play.events.push(Event::Text("Mine".into()));
    play.frame();
    play.click("Save Waypoint");
    play.wait_for("the second waypoint", |s| s.client.waypoints.len() == 2);
    let mine = play.session().client.waypoints[1].position;
    assert_eq!((mine.x - home.position.x, mine.z - home.position.z), (-100, 50));
    // The player follows it, and then deletes it.
    play.click("Waypoint Mine");
    play.click("Show me the direction");
    assert_eq!(play.session().followed, Some(2));
    play.click("Delete");
    play.click("Yes, delete");
    play.wait_for("only one waypoint", |s| s.client.waypoints.len() == 1);
}

#[test]
fn the_keys_open_and_close_the_panels() {
    let mut play = Play::new(Mode::Creative);
    for (key, panel) in [(KeyCode::KeyJ, Panel::Map), (KeyCode::KeyE, Panel::Blocks)] {
        play.tap(key);
        assert_eq!(play.session().panel, panel);
        play.tap(key);
        assert_eq!(play.session().panel, Panel::None);
    }
    play.tap(KeyCode::KeyJ);
    play.wait_for("the villages on the map", |s| s.map.markers.len() > 1);
    play.tap(KeyCode::Escape);
    play.tap(KeyCode::Escape);
    assert_eq!(play.session().panel, Panel::Pause);
    play.run(0.05);
    play.click("Guard this area");
    let feet = play.near(0, 0, 0);
    assert!(play.host(|host| host.is_guarded(feet)));
    play.click("Continue");
    assert_eq!(play.session().panel, Panel::None);
    play.tap(KeyCode::KeyT);
    play.frame();
    play.events.push(Event::Text("Hello".into()));
    play.frame();
    play.events.push(Event::Key { key: egui::Key::Enter, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE });
    play.frame();
    assert_eq!(play.session().panel, Panel::None);
    play.wait_for("the message", |s| s.client.chat.iter().any(|l| l.text == "Hello"));
    play.tap(KeyCode::Escape);
    play.run(0.05);
    play.click("Leave the World");
    assert!(play.leaves);
}

#[test]
fn escape_goes_back_one_step_from_the_settings() {
    let mut play = Play::new(Mode::Survival);
    play.tap(KeyCode::Escape);
    play.run(0.2);
    play.click("Keys and controls");
    assert_eq!(play.session().panel, Panel::Settings);
    play.run(0.2);
    play.control("Map: J");
    play.tap(KeyCode::Escape);
    play.run(0.2);
    assert_eq!(play.session().panel, Panel::Pause);
    play.click("Continue");
    assert_eq!(play.session().panel, Panel::None);
    // The button with the cross closes the other panels.
    for panel in [Panel::Satchel, Panel::Map, Panel::Runes] {
        play.session().open(panel);
        play.run(0.2);
        play.click("Close");
        assert_eq!(play.session().panel, Panel::None);
    }
}

#[test]
fn a_player_makes_a_blue_rug_and_it_stays_blue() {
    let mut play = Play::new(Mode::Survival);
    let (blue, bench) = (Item::block(BlockKind::Rug).with_look(5), play.near(2, 0, 0));
    play.host(|host| host.edit(BlockKind::Workbench, bench));
    play.wait_for_block(BlockKind::Workbench, bench);
    play.give(Thing::Wool, 2);
    play.tap(KeyCode::KeyE);
    play.run(0.5);
    play.click("Furniture");
    play.click("Recipe Rug");
    play.click("Blue Rug");
    play.click("Make Rug");
    play.wait_for("the blue rugs", |s| s.client.satchel.count(blue) == 2);
    play.tap(KeyCode::KeyE);
    let slot = play.session().client.satchel.slots().iter().position(|s| s.as_ref().is_some_and(|s| s.item == blue)).unwrap();
    play.session().select(slot);
    let ground = play.near(0, -1, -2);
    play.run(0.3);
    play.look_at(ground.floor_center() + DVec3::Y * 0.99);
    play.press(RIGHT, 0.05);
    play.run(0.3);
    let rug = ground + IVec3::Y;
    assert_eq!(play.session().client.at(rug), Some(furniture::with_look(BlockKind::Rug.into(), 5)));
    play.press(LEFT, 0.8);
    assert_eq!(play.block(rug), BlockKind::Air);
    let number = play.session().client.number;
    play.host(|host| host.move_player(number, rug.floor_center()));
    play.wait_for("the same rug", |s| s.client.satchel.count(blue) == 2);
}

#[test]
fn a_creative_player_selects_a_color() {
    let mut play = Play::new(Mode::Creative);
    let red = Item::block(BlockKind::Rug).with_look(1);
    play.tap(KeyCode::KeyE);
    assert_eq!(play.session().panel, Panel::Blocks);
    play.run(0.1);
    // The full list is long, so the player selects the group first.
    play.click("Furniture");
    play.click("Rug");
    assert_eq!(play.session().panel, Panel::Blocks);
    play.click("Red Rug");
    assert_eq!((play.session().panel, play.session().held().map(|s| s.item)), (Panel::None, Some(red)));
}
