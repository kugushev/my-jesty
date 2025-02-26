use crate::app::app_context::AppContext;
use crate::app::common::map_spec::MapSpec;
use crate::app::common::math_ex::VectorEx;
use crate::app::common::position::Position;
use crate::app::common::v_screen::VScreen;
use crate::app::game::character::character_class::CharacterClass;
use crate::app::game::character::character_task::CharacterTask;
use crate::app::game::character::Character;
use crate::app::game::game_context::GameContext;
use crate::app::game::mission::map::zone::Zone;
use crate::app::game::mission::npc::{Npc, NpcBound};
use crate::app::game::mission::player_squad::PlayerSquad;
use core::ops::Mul;
use micromath::vector::F32x2;

pub struct Enemy {
    character: Character,
    bound: NpcBound,
}

impl Enemy {
    pub(super) fn new(class: CharacterClass, start_position: Position, bound: NpcBound) -> Self {
        let character = Character::new(class, start_position);
        Self { character, bound }
    }

    pub fn character(&mut self) -> &mut Character {
        &mut self.character
    }

    pub(super) fn update(
        &mut self,
        v_screen: &VScreen,
        player_squad: &mut PlayerSquad,
        app_ctx: &mut AppContext,
        game_ctx: &mut GameContext,
    ) {
        // todo: add common AI agent

        match self.bound {
            NpcBound::Zone(zone) => self.update_in_zone(zone, player_squad, app_ctx),
            NpcBound::Position(_) => {
                // todo: add 'aggro' and 'get back' behaviors
            }
        }

        self.character.update(v_screen, app_ctx, game_ctx);
    }
    fn update_in_zone(
        &mut self,
        zone: Zone,
        _player_squad: &mut PlayerSquad,
        app_ctx: &mut AppContext,
    ) {
        if !matches!(self.character.task(), CharacterTask::None) {
            return;
        }

        let target = zone.get_random_position(app_ctx.random());
        self.character.set_task(CharacterTask::MoveTo {
            target,
            running: false,
        })
    }
}

impl Npc for Enemy {
    fn bound(&self) -> NpcBound {
        self.bound
    }
}
