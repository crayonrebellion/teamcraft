//! Clicks the controls of the settings and of the first screen, as a player does.

use egui::{Context, Event, Modifiers, PointerButton, Pos2, RawInput, Rect};
use teamcraft::model::Model;
use teamcraft::settings::{self, Action};
use teamcraft::ui::menu::Menu;
use teamcraft::ui::options::{self, Options, Topic};
use teamcraft::update::{Release, Step, Updates};
use teamcraft_render::paint::Style;

type Controls = Vec<(String, Rect)>;

const WINDOW: Rect = Rect::from_min_max(Pos2::ZERO, Pos2::new(1180.0, 720.0));

/// Selects a temporary folder, so that no test uses the worlds and the settings of the player.
fn use_test_folder() {
    let folder = std::env::temp_dir().join(format!("teamcraft-panels-{}", std::process::id()));
    settings::set_folder(folder.clone());
    assert_eq!(*settings::folder(), folder, "A test must not use the folder of the player.");
}

fn new_context() -> Context {
    use_test_folder();
    let ctx = Context::default();
    teamcraft::ui::prepare(&ctx);
    ctx.enable_accesskit();
    ctx
}

/// Shows the content one time. Returns the names and the places of all controls.
fn show(ctx: &Context, events: Vec<Event>, content: impl FnMut(&Context)) -> Controls {
    let mut content = content;
    let mut output = ctx.run_pass(RawInput { screen_rect: Some(WINDOW), events, ..Default::default() }, |ctx| content(ctx));
    output.textures_delta.clear();
    let nodes = output.platform_output.accesskit_update.map(|u| u.nodes).unwrap_or_default();
    let place = |node: &egui::accesskit::Node| node.bounds().map(|b| Rect::from_min_max(Pos2::new(b.x0 as f32, b.y0 as f32), Pos2::new(b.x1 as f32, b.y1 as f32)));
    nodes.iter().filter_map(|(_, node)| Some((node.label()?.to_string(), place(node)?))).collect()
}

/// The place of a control. A title can have the same name as a control, and a control is larger.
fn find(controls: &Controls, name: &str) -> Rect {
    let found = controls.iter().filter(|c| c.0 == name).max_by(|a, b| a.1.area().total_cmp(&b.1.area()));
    found.unwrap_or_else(|| panic!("There is no control \"{name}\" in {:?}.", controls.iter().map(|c| &c.0).collect::<Vec<_>>())).1
}

/// The events of one click: the pointer moves, and the button goes down and up.
fn click_events(pos: Pos2) -> [Event; 3] {
    let button = |pressed| Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
    [Event::PointerMoved(pos), button(true), button(false)]
}

struct Screen { ctx: Context, options: Options }

impl Screen {
    fn new() -> Self { Self { ctx: new_context(), options: Options::default() } }

    /// Shows the settings one time. Returns true when the panel closes, and all controls.
    fn show(&mut self, events: Vec<Event>) -> (bool, Controls) {
        let mut closes = false;
        let controls = show(&self.ctx, events, |ctx| closes |= options::show(ctx, &mut self.options));
        (closes, controls)
    }

    /// Clicks the control with this name. Returns true when the panel closes.
    fn click(&mut self, name: &str) -> bool {
        self.show(vec![]);
        let pos = find(&self.show(vec![]).1, name).center();
        click_events(pos).map(|event| self.show(vec![event]).0)[2]
    }
}

#[test]
fn a_player_can_use_each_topic_of_the_settings() {
    let mut screen = Screen::new();
    for style in Style::ALL.into_iter().rev() {
        assert!(!screen.click(style.name()));
        assert_eq!(settings::read(|s| s.style()), style);
    }
    for topic in Topic::ALL {
        screen.click(topic.name());
        assert_eq!(screen.options.topic, topic);
        // All controls stay in the window.
        for (name, rect) in screen.show(vec![]).1 { assert!(WINDOW.contains_rect(rect), "{name} is at {rect:?} in {topic:?}."); }
    }
    screen.click("Screen");
    let old = settings::read(|s| s.shows_guide);
    screen.click("Guide for new players");
    assert_eq!(settings::read(|s| s.shows_guide), !old);

    screen.click("Keys");
    screen.click("Map: J");
    assert_eq!(screen.options.waiting, Some(Action::Map));
    // A click on a different topic stops the wait, so the next key does not change the action.
    screen.click("Sound");
    assert_eq!(screen.options.waiting, None);
    screen.click("Keys");
    screen.click("Map: J");
    assert!(screen.click("Done"));
    assert_eq!(screen.options.waiting, None);
}

/// The settings keep their size when the player selects a different topic.
#[test]
fn all_topics_of_the_settings_have_the_same_size() {
    let mut screen = Screen::new();
    let mut first = None;
    for topic in Topic::ALL {
        screen.options.topic = topic;
        for _ in 0..3 { screen.show(vec![]); }
        let place = screen.ctx.memory(|m| m.area_rect(egui::Id::unique("settings"))).expect("The settings are on the screen.");
        assert_eq!(*first.get_or_insert(place), place, "{topic:?} has a different size or place.");
        // The content of the page ends above the button Done, with space for the taller letters of other systems.
        let controls = screen.show(vec![]).1;
        let end = find(&controls, "Done").min.y - 20.0;
        for (name, rect) in controls.iter().filter(|c| c.0 != "Done") { assert!(rect.max.y <= end, "{name} ends at {} in {topic:?}, and the limit is {end}.", rect.max.y); }
    }
}

#[test]
fn the_button_exit_is_next_to_the_settings_and_ends_the_game() {
    let (ctx, mut menu, mut model) = (new_context(), Menu::default(), Model::default());
    let mut step = |menu: &mut Menu, events| show(&ctx, events, |ctx| menu.show(ctx, &mut model, &Updates::default()));
    // The first screen gets its final place after a few pictures.
    for _ in 0..5 { step(&mut menu, vec![]); }
    let controls = step(&mut menu, vec![]);
    let (exit, settings) = (find(&controls, "Exit"), find(&controls, "Settings"));
    assert!(WINDOW.contains_rect(exit) && exit.min.x > settings.max.x && exit.min.x - settings.max.x < 20.0 && exit.center().y == settings.center().y, "{settings:?} {exit:?}");
    assert!(!menu.wants_exit);
    for event in click_events(exit.center()) { step(&mut menu, vec![event]); }
    assert!(menu.wants_exit);
}

#[test]
fn the_message_about_a_new_version_waits_and_needs_a_click() {
    let (ctx, mut menu, mut model, updates) = (new_context(), Menu::default(), Model::default(), Updates::default());
    let ready = Step::Ready(Release { version: "9.8.7".into(), ..Default::default() });
    let key = |key| Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE };
    let has = |controls: &Controls, name: &str| controls.iter().any(|c| c.0 == name);
    let mut step = |menu: &mut Menu, events| show(&ctx, events, |ctx| menu.show(ctx, &mut model, &updates));
    // Another panel is open, so the message waits. The key that closes this panel does not close the message.
    menu.show_new_world();
    for _ in 0..3 { step(&mut menu, vec![]); }
    updates.set(ready.clone());
    assert!(!has(&step(&mut menu, vec![]), "Skip this version"));
    for _ in 0..3 { step(&mut menu, vec![key(egui::Key::Escape)]); step(&mut menu, vec![]); if has(&step(&mut menu, vec![]), "Skip this version") { break; } }
    assert_eq!(updates.step(), ready);
    // The keys do not start the update.
    for name in [egui::Key::Enter, egui::Key::Space] { step(&mut menu, vec![key(name)]); }
    assert_eq!(updates.step(), ready);
    let controls = step(&mut menu, vec![]);
    let later = find(&controls, "Later").center();
    for event in click_events(later) { step(&mut menu, vec![event]); }
    assert_eq!((updates.step(), settings::read(|s| s.skipped_version.clone())), (Step::None, None));

    updates.set(ready);
    for _ in 0..3 { step(&mut menu, vec![]); }
    let skip = find(&step(&mut menu, vec![]), "Skip this version").center();
    for event in click_events(skip) { step(&mut menu, vec![event]); }
    assert_eq!((updates.step(), settings::read(|s| s.skipped_version.clone())), (Step::None, Some("9.8.7".into())));
}
