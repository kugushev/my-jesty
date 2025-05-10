use crate::app::app_context::AppContext;
use crate::app::common::min;
use crate::app::game::core::attack::attack_kind::AttackKind;
use crate::app::game::core::attack::damage::Damage;
use crate::app::game::core::character::character_class::CharacterClass;
use crate::app::game::core::character::character_stats::CharacterStats;
use crate::app::game::game_context::GameContext;
use crate::utils::SimpleRand;
use alloc::rc::Rc;
use core::cell::RefCell;

pub struct CharacterState {
    class: CharacterClass,
    stats: Rc<RefCell<CharacterStats>>,
    hp: f32,
    dead_counter: Option<f32>,
    attack_cooldown: f32,
}

#[derive(Copy, Clone, Debug)]
pub struct CharacterStateSnapshot {
    pub class: CharacterClass,
    pub hp: f32,
}

impl CharacterState {
    pub fn new(class: CharacterClass, stats: Rc<RefCell<CharacterStats>>) -> Self {
        let max_hp = stats.borrow().max_hp() as f32;
        Self {
            class,
            stats,
            hp: max_hp,
            dead_counter: None,
            attack_cooldown: 0.0,
        }
    }

    pub fn snapshot(&self) -> CharacterStateSnapshot {
        CharacterStateSnapshot {
            class: self.class,
            hp: self.hp,
        }
    }

    pub fn hp(&self) -> i32 {
        self.hp as i32
    }

    pub fn max_hp(&self) -> i32 {
        self.stats.borrow().max_hp()
    }

    pub fn heal(&mut self, amount: i32) {
        self.hp = min(self.hp + amount as f32, self.max_hp() as f32);
        if self.is_dying() && self.hp > 0.0 {
            self.dead_counter = None;
        }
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

    pub fn resurrecting(&mut self, app_ctx: &mut AppContext) -> bool {
        if self.dead_counter.is_none() {
            return false;
        }

        const RESURRECTION_SECONDS: f32 = 5.0;
        let max_hp = self.max_hp() as f32;
        let hp_increment = (max_hp / RESURRECTION_SECONDS) * app_ctx.delta_time();

        self.hp += hp_increment;
        if self.hp >= max_hp {
            self.hp = max_hp;
            self.dead_counter = None;
            true
        } else {
            false
        }
    }

    pub fn apply_damage(&mut self, damage: Damage) -> i32 {
        let reduced = self.stats.borrow().reduce_damage(damage);
        self.apply_direct_damage(reduced);
        reduced
    }

    pub fn apply_direct_damage(&mut self, amount: i32) {
        self.hp -= amount as f32;
        if self.hp <= 0.0 {
            const DYING_TIME: f32 = 2.0;
            self.dead_counter = Some(DYING_TIME);
        }
    }

    pub fn issue_attack(
        &mut self,
        kind: AttackKind,
        random: &mut SimpleRand
    ) -> Option<Damage> {
        if !self.is_dying() && self.attack_cooldown <= 0.0 {
            const ATTACK_COOLDOWN: f32 = 1.0;
            self.attack_cooldown = ATTACK_COOLDOWN;
            let (damage, is_crit) = self.stats.borrow().get_damage(kind, random);

            Some(Damage::new(kind, damage, is_crit))
        } else {
            None
        }
    }

    pub fn next_attack_kind(&self, random: &mut SimpleRand) -> AttackKind {
        let attacks = self.class.attacks();
        *random.next_item(&attacks).expect("No attack kind 0_o")
    }

    pub(in crate::app::game) fn update(
        &mut self,
        app_ctx: &mut AppContext,
        _game_ctx: &mut GameContext,
    ) {
        if let Some(dead_counter) = &mut self.dead_counter {
            *dead_counter -= app_ctx.delta_time();
        }

        self.attack_cooldown -= app_ctx.delta_time();
    }
}
