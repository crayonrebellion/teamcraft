//! Clicks the controls of the settings and of the first screen, as a player does.

use egui::{Context, Event, Modifiers, PointerButton, Pos2, RawInput, Rect, vec2};
use glimmerdeep::settings::{self, Action};
use glimmerdeep::ui::options::{self, Options, Topic};
use glimmer_render::paint::Style;

struct Screen { ctx: Context, options: Options }

impl Screen {
    fn new() -> Self {
        let ctx = Context::default();
        glimmerdeep::ui::prepare(&ctx);
        ctx.enable_accesskit();
        Self { ctx, options: Options::default() }
    }

    /// Shows the settings one time. Returns true when the panel closes, and the names and places of all controls.
    fn show(&mut self, events: Vec<Event>) -> (bool, Vec<(String, Rect)>) {
        let input = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1180.0, 720.0))), events, ..Default::default() };
        let mut closes = false;
        let mut output = self.ctx.run_pass(input, |ctx| closes |= options::show(ctx, &mut self.options));
        output.textures_delta.clear();
        let nodes = output.platform_output.accesskit_update.map(|u| u.nodes).unwrap_or_default();
        let place = |node: &egui::accesskit::Node| node.bounds().map(|b| Rect::from_min_max(Pos2::new(b.x0 as f32, b.y0 as f32), Pos2::new(b.x1 as f32, b.y1 as f32)));
        (closes, nodes.iter().filter_map(|(_, node)| Some((node.label()?.to_string(), place(node)?))).collect())
    }

    /// Clicks the control with this name. Returns true when the panel closes.
    fn click(&mut self, name: &str) -> bool {
        self.show(vec![]);
        let controls = self.show(vec![]).1;
        // A title can have the same name as a control, and a control is larger.
        let found = controls.iter().filter(|c| c.0 == name).max_by(|a, b| a.1.area().total_cmp(&b.1.area()));
        let pos = found.unwrap_or_else(|| panic!("There is no control \"{name}\" in {:?}.", controls.iter().map(|c| &c.0).collect::<Vec<_>>())).1.center();
        let button = |pressed| Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
        self.show(vec![Event::PointerMoved(pos)]);
        self.show(vec![button(true)]);
        self.show(vec![button(false)]).0
    }
}

#[test]
fn a_player_can_use_each_topic_of_the_settings() {
    settings::set_folder(std::env::temp_dir().join(format!("glimmerdeep-panels-{}", std::process::id())));
    let mut screen = Screen::new();
    for style in Style::ALL.into_iter().rev() {
        assert!(!screen.click(style.name()));
        assert_eq!(settings::read(|s| s.style()), style);
    }
    for topic in Topic::ALL {
        screen.click(topic.name());
        assert_eq!(screen.options.topic, topic);
        // All controls stay in the window.
        for (name, rect) in screen.show(vec![]).1 { assert!(Rect::from_min_size(Pos2::ZERO, vec2(1180.0, 720.0)).contains_rect(rect), "{name} is at {rect:?} in {topic:?}."); }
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
    let _ = std::fs::remove_dir_all(settings::folder());
}
