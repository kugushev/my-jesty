use crate::app::app_context::AppContext;
use crate::app::common::position::Position;
use crate::app::common::v_screen::VScreen;
use crate::app::game::common::attack::attack_kind::AttackKind;
use crate::app::game::common::attack::attacker::Attackable;
use crate::app::game::common::character::character_task::CharacterTask;
use crate::app::game::common::character::{Character, MELEE_DISTANCE};
use crate::app::game::game_context::GameContext;
use crate::app::game::mission::map::zone::Zone;
use crate::app::game::mission::npc::NpcBound;
use crate::app::game::mission::heroes::Heroes;
use micromath::vector::Vector;

#[derive(Default)]
pub(super) struct EnemyAI;

pub(super) enum Decision<'a> {
    Nothing,
    Attack {
        kind: AttackKind,
        target: &'a mut dyn Attackable,
    },
    Move {
        target: Position,
        running: bool,
    },
}

impl EnemyAI {
    pub(super) fn update(&mut self, _app_ctx: &mut AppContext, _game_ctx: &mut GameContext) {}

    pub(super) fn think<'a>(
        &mut self,
        bound: NpcBound,
        me: &Character,
        _v_screen: &VScreen,
        player_squad: &'a mut Heroes,
        app_ctx: &mut AppContext,
        _game_ctx: &mut GameContext,
    ) -> Decision<'a> {
        if me.state().is_dying() {
            return Decision::Nothing;
        }

        match bound {
            NpcBound::Zone(zone) => self.update_in_zone(me, zone, player_squad, app_ctx),
            NpcBound::Position(_) => {
                // todo: add 'aggro' and 'get back' behaviors
                Decision::Nothing
            }
        }
    }

    fn update_in_zone<'a>(
        &mut self,
        me: &Character,
        zone: Zone,
        player_squad: &'a mut Heroes,
        app_ctx: &mut AppContext,
    ) -> Decision<'a> {
        match me.task() {
            CharacterTask::None => self.random_walk(zone, app_ctx),
            CharacterTask::MoveTo { .. } => self.handle_aggro(me, zone, player_squad, app_ctx),
            CharacterTask::Attack { .. } => Decision::Nothing,
        }
    }

    fn handle_aggro<'a>(
        &mut self,
        me: &Character,
        zone: Zone,
        player_squad: &'a mut Heroes,
        app_ctx: &mut AppContext,
    ) -> Decision<'a> {
        let my_point = me.position().vec();
        for hero in player_squad.heroes_mut() {
            if hero.character().state().is_dying() {
                continue;
            }

            let hero_position = hero.character().position();
            if !zone.is_in_zone(hero_position) {
                continue;
            }

            let hero_point = hero_position.vec();
            const AGGRO_DISTANCE: f32 = 100.0;
            let distance = my_point.distance(hero_point);

            if distance < AGGRO_DISTANCE {
                return if distance <= MELEE_DISTANCE {
                    let kind = me.state().next_attack_kind(app_ctx.random());
                    Decision::Attack { kind, target: hero }
                } else {
                    Decision::Move {
                        target: hero_position,
                        running: true,
                    }
                };
            }
        }

        Decision::Nothing
    }

    fn random_walk<'a>(&mut self, zone: Zone, app_ctx: &mut AppContext) -> Decision<'a> {
        let target = zone.get_random_position(app_ctx.random());
        Decision::Move {
            target,
            running: false,
        }
    }
}
