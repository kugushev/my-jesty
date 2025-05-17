use crate::app::app_context::AppContext;
use crate::app::event::action::Action;
use crate::app::event::Event;
use crate::app::game::core::character::character_stats::CharacterStatsSnapshot;
use crate::app::game::core::heroes_info::hero_id::HeroID;
use crate::app::game::encounter::heroes::Heroes;
use crate::app::game::encounter::main_menu::event_menu::event_menu_page::EventMenuPage;
use crate::app::game::encounter::main_menu::event_menu::event_menu_state::EventMenuState;
use crate::app::game::encounter::map::zone::Zone;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

pub(super) struct EventMenuSelectHero {
    action: Action,
    pub page: EventMenuPage,
    available_heroes: Vec<(HeroID, CharacterStatsSnapshot)>,
}

impl EventMenuSelectHero {
    pub fn new(player_squad: &Heroes, action: &Action) -> Self {
        let mut text = action.caption_with_attribute_check();
        let heroes = player_squad
            .heroes()
            .iter()
            .filter(|h| !h.character().state().is_dying())
            .collect::<Vec<_>>();

        let buttons = heroes
            .iter()
            .map(|h| {
                let stats = h.character().stats().borrow().snapshot();

                let mut hero_stats = String::new();
                for attribute in action.attribute_check() {
                    let value = attribute.get_value(stats);
                    hero_stats.push_str(format!(" {}:{}", attribute, value).as_str());
                }

                format!("{} {}", h.id().name(), hero_stats)
            })
            .collect();

        let available_heroes = heroes
            .iter()
            .map(|h| (h.id(), h.character().stats_snapshot()))
            .collect();

        let page = EventMenuPage::new(text.as_str(), buttons);
        Self {
            action: action.clone(),
            page,
            available_heroes,
        }
    }

    pub fn handle_selected(
        &mut self,
        _event: &Event,
        event_zone: Zone,
        player_squad: &Heroes,
        selected: usize,
        app_ctx: &mut AppContext,
    ) -> Option<EventMenuState> {
        if selected >= self.available_heroes.len() {
            println!("Error: unexpected selected hero");
            return self.fallback(&player_squad, app_ctx, event_zone);
        }

        let selected_hero = self.available_heroes.get(selected);
        let (hero, stats) = if let Some(hero) = selected_hero {
            hero
        } else {
            return self.fallback(&player_squad, app_ctx, event_zone);
        };

        let complexity = event_zone.spec().get_zone_level(event_zone.id());
        let result = self.action.execute(*stats, complexity, app_ctx.random());

        Some(EventMenuState::results(*hero, result))
    }

    fn fallback(
        &mut self,
        player_squad: &&Heroes,
        app_ctx: &mut AppContext,
        event_zone: Zone,
    ) -> Option<EventMenuState> {
        let rand_hero = app_ctx
            .random()
            .next_range(0, player_squad.heroes().len() as i32);
        let rand_hero = &player_squad.heroes()[rand_hero as usize];

        let complexity = event_zone.spec().get_zone_level(event_zone.id());
        let result = self.action.execute(
            rand_hero.character().stats_snapshot(),
            complexity,
            app_ctx.random(),
        );

        Some(EventMenuState::results(rand_hero.id(), result))
    }
}
