use crate::app::game::core::attack::attack_kind::AttackKind;
use crate::app::game::core::character::character_class::CharacterClass;
use alloc::format;
use pd::graphics::bitmap;
use pd::graphics::bitmap::table::BitmapTable;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CharacterAnimationKind {
    Attack(AttackKind),
    Idle,
    Walk,
    Run,
    Hurt,
    Die,
}

impl CharacterAnimationKind {
    pub fn is_one_shot(&self) -> bool {
        match self {
            CharacterAnimationKind::Attack(_) => true,
            CharacterAnimationKind::Idle => false,
            CharacterAnimationKind::Walk => false,
            CharacterAnimationKind::Run => false,
            CharacterAnimationKind::Hurt => true,
            CharacterAnimationKind::Die => true,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CharacterAnimationDirection {
    Down,
    Up,
    Left,
    Right,
}

pub struct CharacterAnimationsSpritesheets {
    pub idle_up: BitmapTable<bitmap::api::Cache>,
    pub idle_down: BitmapTable<bitmap::api::Cache>,
    pub idle_side: BitmapTable<bitmap::api::Cache>,
    pub walk_up: BitmapTable<bitmap::api::Cache>,
    pub walk_down: BitmapTable<bitmap::api::Cache>,
    pub walk_side: BitmapTable<bitmap::api::Cache>,
    pub run_up: BitmapTable<bitmap::api::Cache>,
    pub run_down: BitmapTable<bitmap::api::Cache>,
    pub run_side: BitmapTable<bitmap::api::Cache>,
    pub hurt_up: BitmapTable<bitmap::api::Cache>,
    pub hurt_down: BitmapTable<bitmap::api::Cache>,
    pub hurt_side: BitmapTable<bitmap::api::Cache>,
    pub die_up: BitmapTable<bitmap::api::Cache>,
    pub die_down: BitmapTable<bitmap::api::Cache>,
    pub die_side: BitmapTable<bitmap::api::Cache>,
    pub stab_up: Option<BitmapTable<bitmap::api::Cache>>,
    pub stab_down: Option<BitmapTable<bitmap::api::Cache>>,
    pub stab_side: Option<BitmapTable<bitmap::api::Cache>>,
    pub swing_up: Option<BitmapTable<bitmap::api::Cache>>,
    pub swing_down: Option<BitmapTable<bitmap::api::Cache>>,
    pub swing_side: Option<BitmapTable<bitmap::api::Cache>>,
    pub spell_up: Option<BitmapTable<bitmap::api::Cache>>,
    pub spell_down: Option<BitmapTable<bitmap::api::Cache>>,
    pub spell_side: Option<BitmapTable<bitmap::api::Cache>>,
}

impl CharacterAnimationsSpritesheets {
    pub fn new(class: CharacterClass) -> Self {
        let prefix = match class {
            // heroes
            CharacterClass::Barbarian => "barbarian",
            CharacterClass::Rogue => "rogue",
            CharacterClass::Witch => "witch",
            CharacterClass::Warrior => "warrior",
            CharacterClass::Priest => "priest",
            CharacterClass::Ranger => "ranger",
            CharacterClass::Monk => "monk",
            // enemies
            CharacterClass::Orc => "orc",
            CharacterClass::Goblin => "goblin",
            CharacterClass::Hag => "hag",
            CharacterClass::Blackguard => "blackguard",
            CharacterClass::Demon => "demon",
            CharacterClass::Drow => "drow",
            CharacterClass::Wrath => "wrath"
        };

        create(prefix)
    }
}

fn create(folder: &str) -> CharacterAnimationsSpritesheets {
    CharacterAnimationsSpritesheets {
        idle_up: load_bitmap_table(folder, "Weapon Idle Up Sheet001"),
        idle_down: load_bitmap_table(folder, "Weapon Idle Down Sheet001"),
        idle_side: load_bitmap_table(folder, "Weapon Idle Side Sheet001"),
        walk_up: load_bitmap_table(folder, "Weapon Walk Up Sheet001"),
        walk_down: load_bitmap_table(folder, "Weapon Walk Down Sheet001"),
        walk_side: load_bitmap_table(folder, "Weapon Walk Side Sheet001"),
        run_up: load_bitmap_table(folder, "Weapon Run Up Sheet001"),
        run_down: load_bitmap_table(folder, "Weapon Run Down Sheet001"),
        run_side: load_bitmap_table(folder, "Weapon Run Side Sheet001"),
        hurt_up: load_bitmap_table(folder, "Hurt Up Sheet001"),
        hurt_down: load_bitmap_table(folder, "Hurt Down Sheet001"),
        hurt_side: load_bitmap_table(folder, "Hurt Side Sheet001"),
        die_up: load_bitmap_table(folder, "Die Up Sheet001"),
        die_down: load_bitmap_table(folder, "Die Down Sheet001"),
        die_side: load_bitmap_table(folder, "Die Side Sheet001"),
        stab_up: load_bitmap_table_safe(folder, "Stab Up Sheet001"),
        stab_down: load_bitmap_table_safe(folder, "Stab Down Sheet001"),
        stab_side: load_bitmap_table_safe(folder, "Stab Side Sheet001"),
        swing_up: load_bitmap_table_safe(folder, "Swing Up Sheet001"),
        swing_down: load_bitmap_table_safe(folder, "Swing Down Sheet001"),
        swing_side: load_bitmap_table_safe(folder, "Swing Side Sheet001"),
        spell_up: load_bitmap_table_safe(folder, "Spell Up Sheet001"),
        spell_down: load_bitmap_table_safe(folder, "Spell Down Sheet001"),
        spell_side: load_bitmap_table_safe(folder, "Spell Side Sheet001"),
    }
}

fn load_bitmap_table_safe(folder: &str, file: &str) -> Option<BitmapTable<bitmap::api::Cache>> {
    let path = format!("assets/img/chars/spritesheets/{folder}/{file}");
    let tbl = BitmapTable::<bitmap::api::Cache>::load(path);
    match tbl {
        Ok(result) => Some(result),
        Err(_) => None,
    }
}

fn load_bitmap_table(folder: &str, file: &str) -> BitmapTable<bitmap::api::Cache> {
    load_bitmap_table_safe(folder, file).expect(folder)
}
