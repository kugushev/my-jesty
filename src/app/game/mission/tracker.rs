use crate::app::game::game_context::GameContext;
use crate::app::game::game_state::GameStateIntent;
use crate::app::game::mission::enemies::Enemies;
use crate::app::game::mission::heroes::Heroes;

#[derive(Default)]
pub(super) struct Tracker {}

impl Tracker {
    pub(crate) fn update(
        &mut self,
        heroes: &Heroes,
        enemies: &Enemies,
        game_ctx: &mut GameContext,
    ) {
        let mut all_heroes_are_dead = true;
        for hero in heroes.heroes() {
            all_heroes_are_dead &= hero.character().state().is_dead();
        }
        if all_heroes_are_dead {
            if let Some(mission) = game_ctx.incomplete_mission() {
                game_ctx.open_game_scene(GameStateIntent::Debriefing {
                    heroes_info: heroes.into(),
                    mission,
                    success: false,
                });
                return;
            } else {
                println!("No mission available for loose");
            }
        }

        if enemies.enemies().count() == 0 {
            if let Some(mission) = game_ctx.incomplete_mission() {
                game_ctx.complete_mission();
                game_ctx.open_game_scene(GameStateIntent::Debriefing {
                    heroes_info: heroes.into(),
                    mission,
                    success: true,
                });
                return;
            } else {
                println!("No mission available for win");
            }
        }
    }
}
