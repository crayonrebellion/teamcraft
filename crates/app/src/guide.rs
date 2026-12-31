//! Shows the player one small goal at a time. The game saves the goals for each world.

use crate::session::{Panel, Session};
use crate::settings::{self, Action};
use teamcraft_audio::Sound;
use teamcraft_rules::*;
use teamcraft_net::{ClientState, EntityKind};

#[derive(Clone, Copy, PartialEq, Debug)]
enum Goal { Walk, Map, Fly, Blocks, Friend, Dragon, Underglow, Wood, Workbench, Pick, BetterPick, Light, Trade, Bedroll, WellHeart, FindUnderglow, Lights, Egg, Grow }

const CREATIVE: [Goal; 7] = [Goal::Walk, Goal::Map, Goal::Fly, Goal::Blocks, Goal::Friend, Goal::Dragon, Goal::Underglow];
const SURVIVAL: [Goal; 16] = [
    Goal::Walk, Goal::Map, Goal::Wood, Goal::Workbench, Goal::Pick, Goal::BetterPick, Goal::Light, Goal::Friend, Goal::Trade, Goal::Dragon, Goal::Bedroll, Goal::WellHeart, Goal::FindUnderglow, Goal::Lights, Goal::Egg, Goal::Grow,
];

#[derive(Default)]
pub struct Guide {
    /// The title, the text, and the number of the present goal.
    pub shown: Option<(&'static str, String, String)>,
    goals: &'static [Goal],
    index: usize,
    save_name: Option<String>,
    next_check: f64,
    walked: f64,
    has_opened_blocks: bool,
    has_opened_map: bool,
    has_traded: bool,
}

impl Goal {
    fn title(self) -> &'static str {
        match self {
            Goal::Walk => "Walk around",
            Goal::Map => "Open the map",
            Goal::Fly => "Fly",
            Goal::Blocks => "Select a block",
            Goal::Friend => "Find an animal friend",
            Goal::Dragon => "Fly on a dragon",
            Goal::Underglow => "Visit the Underglow",
            Goal::Wood => "Get wood",
            Goal::Workbench => "Make a workbench",
            Goal::Pick => "Make a pick",
            Goal::BetterPick => "Make a better pick",
            Goal::Light => "Make light",
            Goal::Trade => "Trade with a villager",
            Goal::Bedroll => "Make a bed or a bedroll",
            Goal::WellHeart => "Make a Well Heart",
            Goal::FindUnderglow => "Go to the Underglow",
            Goal::Lights => "Bring the light back",
            Goal::Egg => "Put the dragon egg on the ground",
            Goal::Grow => "Fly on your own dragon",
        }
    }

    fn hint(self) -> String {
        let key = settings::key;
        match self {
            Goal::Walk => format!("Move with {0}, {1}, {2}, and {3}. Press {0} two times to run. Turn with the mouse. Press {4} to jump.", key(Action::Forward), key(Action::Left), key(Action::Back), key(Action::Right), key(Action::Jump)),
            Goal::Map => format!("Press {} to open the map. The small houses are villages. Their chests have useful items.", key(Action::Map)),
            Goal::Fly => format!("Press {} two times quickly. Hold it to rise, and hold {} to sink.", key(Action::Jump), key(Action::Sneak)),
            Goal::Blocks => format!("Press {} to see all blocks. Click a block to put it in the bar.", key(Action::Inventory)),
            Goal::Friend => "Right-click a wild wolf with bones, a wild horse with apples, a wild bird with grain seeds, or a cat with fish. A tame animal follows you. Honeycomb helps a pet that lost its health.".into(),
            Goal::Dragon => format!("Put your blade away, because a blade makes a wild dragon angry. Right-click the dragon with fish. When it is tame, right-click it again. Look where you want to fly, and hold {}.", key(Action::Forward)),
            Goal::Underglow => format!("The map ({}) shows the nearest ancient well. Right-click the well two times.", key(Action::Map)),
            Goal::Wood => "Look at the trunk of a tree. Hold the left mouse button until the block breaks. Then walk to the item.".into(),
            Goal::Workbench => format!("Press {}. Make planks from the wood, then sticks, and then a workbench.", key(Action::Inventory)),
            Goal::Pick => "Break tall grass for fiber, and make cord. Put the workbench on the ground, stand near it, and make a wood pick.".into(),
            Goal::BetterPick => "Dig stone with the wood pick. A stone pick is faster, and it can dig copper.".into(),
            Goal::Light => "Find coal and copper in the ground. A kiln melts copper and makes glass. Then make lanterns. Light keeps creatures away.".into(),
            Goal::Trade => "People live in the villages. Each villager has a job. Right-click a villager to trade items for items.".into(),
            Goal::Bedroll => "Cut the wool of sheep or woolbacks with shears. When all players use a bed at night, the morning comes.".into(),
            Goal::WellHeart => "Iron and starglass are deep in the ground. Get starglass with an iron pick, and make a Well Heart.".into(),
            Goal::FindUnderglow => format!("The map ({}) shows the nearest ancient well. Use the Well Heart there, and then use the well.", key(Action::Map)),
            Goal::Lights => "The map shows the Tide Bell. Wear strong armor, and bring your family. Then ring the bell. Jump over the waves, and hide from the light behind a pillar. Attack the Tide Warden when it rests and its heart is gold.".into(),
            Goal::Egg => "The Tide Warden leaves an egg for you. Go back to the world above, and right-click the ground with the egg. The baby dragon comes out after one day.".into(),
            Goal::Grow => "Right-click your dragon with berries, fruit, fish, or meat. A dragon with food grows, and after one day it can carry you.".into(),
        }
    }
}

impl Guide {
    fn is_done(&mut self, goal: Goal, session: &Session) -> bool {
        let has = |test: &dyn Fn(Item) -> bool| session.client.satchel.slots().iter().flatten().any(|s| test(s.item));
        let has_block = |kind: BlockKind| has(&|i| i.as_block() == Some(kind));
        let is_in_underglow = underglow::contains_x(session.body.position.x);
        // A goal with a panel is complete when the player opened the panel and closed it.
        let mut visit = |panel: Panel, seen: fn(&mut Guide) -> &mut bool| {
            if session.panel == panel { *seen(self) = true; }
            *seen(self) && session.panel == Panel::None
        };
        match goal {
            Goal::Walk => self.walked > 12.0,
            Goal::Map => visit(Panel::Map, |g| &mut g.has_opened_map),
            Goal::Blocks => visit(Panel::Blocks, |g| &mut g.has_opened_blocks),
            Goal::Trade => visit(Panel::Trade, |g| &mut g.has_traded),
            Goal::Fly => session.body.is_flying,
            Goal::Friend => session.client.horse().is_some() || session.client.entities.values().any(|e| {
                matches!(e.state.kind, EntityKind::Horse | EntityKind::Wolf | EntityKind::Bird | EntityKind::Cat | EntityKind::Dragon | EntityKind::Fanhorn)
                    && AnimalLook::from_detail(e.state.detail).is_tame && session.is_near(e.state.position, 8.0)
            }),
            Goal::Dragon => session.client.rides_dragon(),
            Goal::Wood => [BlockKind::AmberLog, BlockKind::SilverLog, BlockKind::NeedleLog, BlockKind::BlossomLog, BlockKind::GiantLog, BlockKind::PalmLog, BlockKind::SunLog].iter().any(|k| has_block(*k)),
            Goal::Workbench => has_block(BlockKind::Workbench) || session.stations.contains(&Station::Workbench),
            Goal::Pick => has(&|i| i.tool().is_some_and(|t| t.kind == ToolKind::Pick)),
            Goal::BetterPick => has(&|i| i.tool().is_some_and(|t| t.kind == ToolKind::Pick && t.tier >= 2)),
            Goal::Light => has_block(BlockKind::Lantern),
            Goal::Bedroll => has_block(BlockKind::Bedroll) || has_block(BlockKind::Bed),
            Goal::WellHeart => has(&|i| i.as_thing() == Some(Thing::WellHeart)) || is_in_underglow,
            Goal::Underglow | Goal::FindUnderglow => is_in_underglow,
            Goal::Lights => session.client.is_light_back,
            Goal::Egg => session.client.entities.values().any(|e| e.state.kind == EntityKind::Dragon && AnimalCoat::from_value(e.state.coat).is_colossal && AnimalLook::from_detail(e.state.detail).owner_color == session.client.color),
            Goal::Grow => session.client.horse().and_then(|id| session.client.entities.get(&id)).is_some_and(|e| AnimalCoat::from_value(e.state.coat).is_colossal),
        }
    }

    /// Returns a sound when the player completes a goal.
    pub fn update(&mut self, session: &Session, time: f64) -> Option<Sound> {
        let seed = session.client.seed.filter(|_| session.client.state == ClientState::Playing && session.ready_part > 0.6)?;
        if session.panel == Panel::None { self.walked += session.ground_speed() * time; }
        if session.now < self.next_check { return None; }
        self.next_check = session.now + 0.4;
        let is_creative = session.client.is_creative;
        let name = self.save_name.get_or_insert_with(|| format!("guide.{seed}.{is_creative}")).clone();
        if self.goals.is_empty() {
            self.goals = if is_creative { &CREATIVE } else { &SURVIVAL };
            self.index = settings::read(|s| s.guides.get(&name).copied().unwrap_or(0));
        }
        let mut sound = None;
        if let Some(goal) = self.goals.get(self.index).copied() && self.is_done(goal, session) {
            self.index += 1;
            settings::change(|s| s.guides.insert(name, self.index));
            sound = Some(Sound::Glimmer);
        }
        let goal = self.goals.get(self.index).filter(|_| settings::read(|s| s.shows_guide));
        self.shown = goal.map(|g| (g.title(), g.hint(), format!("{} of {}", self.index + 1, self.goals.len())));
        sound
    }
}
