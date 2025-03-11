use crate::app::app_context::AppContext;
use crate::app::common::min;
use crate::app::game::attack::attack_kind::AttackKind;
use crate::app::game::attack::damage::Damage;
use crate::app::game::character::character_class::CharacterClass;
use crate::app::game::game_context::GameContext;
use crate::utils::SimpleRand;

pub struct CharacterState {
    class: CharacterClass,
    hp: f32,
    max_hp: f32,
    dead_counter: Option<f32>,
    attack_cooldown: f32,
}

impl CharacterState {
    pub fn new(class: CharacterClass) -> Self {
        let hitpoints = match class {
            CharacterClass::Rogue => 15.0,
            CharacterClass::Warrior => 15.0,
            CharacterClass::Mage => 15.0,
            CharacterClass::Militia => 15.0,
            CharacterClass::Orc => 10.0,
            CharacterClass::Goblin => 5.0,
            CharacterClass::DarkKnight => 20.0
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
        self.hp as i32
    }

    pub fn max_hp(&self) -> i32 {
        self.max_hp as i32
    }
    pub fn heal(&mut self, amount: i32) {
        self.hp = min(self.hp + amount as f32, self.max_hp)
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

    pub fn resurrect(&mut self, app_ctx: &mut AppContext) {
        if self.dead_counter.is_none() {
            return;
        }

        const RESURRECTION_SECONDS: f32 = 5.0;

        let hp_increment = (self.max_hp / RESURRECTION_SECONDS) * app_ctx.delta_time();
        self.hp += hp_increment;
        println!("Resurrect {}+{} / {}", self.hp, hp_increment, self.max_hp);

        if self.hp >= self.max_hp {
            self.hp = self.max_hp;
            self.dead_counter = None;
        }
    }

    pub fn apply_damage(&mut self, damage: Damage) {
        self.hp -= damage.amount();
        if self.hp <= 0.0 {
            const DYING_TIME: f32 = 2.0;
            self.dead_counter = Some(DYING_TIME);
        }
    }

    pub fn issue_attack(&mut self, kind: AttackKind) -> Option<Damage> {
        if !self.is_dying() && self.attack_cooldown <= 0.0 {
            const ATTACK_COOLDOWN: f32 = 1.0;
            self.attack_cooldown = ATTACK_COOLDOWN;
            Some(Damage::new(kind, 1.0))
        } else {
            None
        }
    }

    pub fn next_attack_kind(&self, random: &mut SimpleRand) -> AttackKind {
        let attacks = self.class.attacks();
        *random.next_item(&attacks).expect("No attack kind 0_o")
    }
}
