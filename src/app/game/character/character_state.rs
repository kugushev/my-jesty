use crate::app::app_context::AppContext;
use crate::app::game::attack::attack_kind::AttackKind;
use crate::app::game::attack::damage::Damage;
use crate::app::game::character::character_class::CharacterClass;
use crate::app::game::game_context::GameContext;
use crate::utils::SimpleRand;

pub struct CharacterState {
    class: CharacterClass,
    hp: i32,
    max_hp: i32,
    dead_counter: Option<f32>,
    attack_cooldown: f32,
}

impl CharacterState {
    pub fn new(class: CharacterClass) -> Self {
        let hitpoints = match class {
            CharacterClass::Rogue => 10,
            CharacterClass::Warrior => 20,
            CharacterClass::Orc => 5,
        };
        Self {
            class,
            hp: hitpoints,
            max_hp: hitpoints,
            dead_counter: None,
            attack_cooldown: 0.0,
        }
    }

    pub(super) fn update(&mut self, app_ctx: &mut AppContext, _game_ctx: &mut GameContext) {
        if let Some(dead_counter) = &mut self.dead_counter {
            *dead_counter -= app_ctx.delta_time();
        }

        self.attack_cooldown -= app_ctx.delta_time();
    }

    pub fn hp(&self) -> i32 {
        self.hp
    }

    pub fn max_hp(&self) -> i32 {
        self.max_hp
    }

    pub fn is_dying(&self) -> bool {
        self.dead_counter.is_some()
    }

    pub fn is_dead(&self) -> bool {
        if let Some(dead_counter) = self.dead_counter {
            dead_counter < 0.0
        } else {
            false
        }
    }

    pub fn apply_damage(&mut self, damage: Damage) {
        self.hp -= damage.amount();
        if self.hp <= 0 {
            const DYING_TIME: f32 = 2.0;
            self.dead_counter = Some(DYING_TIME);
        }
    }

    pub fn issue_attack(&mut self, kind: AttackKind) -> Option<Damage> {
        if !self.is_dying() && self.attack_cooldown <= 0.0 {
            const ATTACK_COOLDOWN: f32 = 1.0;
            self.attack_cooldown = ATTACK_COOLDOWN;
            Some(Damage::new(kind, 1))
        } else {
            None
        }
    }

    pub fn next_attack_kind(&self, random: &mut SimpleRand) -> AttackKind {
        let attacks = self.class.attacks();
        *random.next_item(&attacks).expect("No attack kind 0_o")
    }
}
