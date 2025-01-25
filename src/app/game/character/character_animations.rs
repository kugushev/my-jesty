use crate::app::game::character::character_class::CharacterClass;
use alloc::format;
use pd::graphics::bitmap;
use pd::graphics::bitmap::table::BitmapTable;

pub const CHARACTER_ANIMATIONS_FPS: usize = 50;
pub const CHARACTER_ANIMATIONS_DURATION: f32 = 1.;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CharacterAnimationKind {
    Attack,
    Idle,
    Walk,
    Run,
    Hurt,
    Die,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CharacterAnimationDirection {
    Down,
    Up,
    Left,
    Right
}

pub struct CharacterAnimationsSpritesheets {
    pub attack_up: BitmapTable<bitmap::api::Cache>,
    pub attack_down: BitmapTable<bitmap::api::Cache>,
    pub attack_side: BitmapTable<bitmap::api::Cache>,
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
}

impl CharacterAnimationsSpritesheets {
    pub fn new(class: CharacterClass) -> Self {
        let prefix = match class {
            CharacterClass::Rogue => "rogue",
        };

        create(prefix)
    }
}

fn create(folder: &str) -> CharacterAnimationsSpritesheets {
    CharacterAnimationsSpritesheets {
        attack_up: load_bitmap_table(folder, "Attack Up Sheet001"),
        attack_down: load_bitmap_table(folder, "Attack Down Sheet001"),
        attack_side: load_bitmap_table(folder, "Attack Side Sheet001"),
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
    }
}

fn load_bitmap_table(folder: &str, file: &str) -> BitmapTable<bitmap::api::Cache> {
    let path = format!("assets/img/chars/spritesheets/{folder}/{file}");
    BitmapTable::<bitmap::api::Cache>::load(path).expect("Failed to load bitmap")
}
