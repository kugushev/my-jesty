use crate::app::common::ui::LineGen;
use crate::app::game::core::character::character_class::CharacterClass;
use crate::app::game::core::heroes_info::hero_id::HeroID;
use crate::app::game::core::heroes_info::hero_info::HeroInfo;
use crate::utils::SimpleRand;
use alloc::collections::BTreeMap;
use alloc::ffi::NulError;
use alloc::format;
use alloc::string::ToString;
use pd::graphics::api::Cache;
use pd::graphics::Graphics;
use CharacterClass::*;

pub mod hero_id;
pub mod hero_info;

pub struct HeroesInfo {
    heroes: BTreeMap<HeroID, HeroInfo>,
}

impl HeroesInfo {
    pub fn generate(random: &mut SimpleRand) -> Self {
        let mut heroes = BTreeMap::new();

        generate_hero("Kokan", Barbarian, &mut heroes, random);
        generate_hero("Knife", Rogue, &mut heroes, random);
        generate_hero("Spelly", Witch, &mut heroes, random);
        generate_hero("Grunty", Warrior, &mut heroes, random);
        generate_hero("Vita", Priest, &mut heroes, random);
        generate_hero("Pike", Ranger, &mut heroes, random);
        generate_hero("Zo", Monk, &mut heroes, random);

        fn generate_hero(
            name: &'static str,
            character_class: CharacterClass,
            mut heroes: &mut BTreeMap<HeroID, HeroInfo>,
            random: &mut SimpleRand,
        ) {
            let id = HeroID::new(name);
            let hero = HeroInfo::gen(id, character_class, random);
            heroes.insert(id, hero);
        }

        Self { heroes }
    }

    pub fn heroes(&self) -> &BTreeMap<HeroID, HeroInfo> {
        &self.heroes
    }

    pub fn draw_ui(&self, gfx: &mut Graphics<Cache>, x: i32, y: i32) -> Result<(), NulError> {
        let mut line_gen = LineGen::new(y);
        gfx.draw_text("HEROES", x, line_gen.next())?;
        line_gen.next();
        for (id, hero) in &self.heroes {
            gfx.draw_text(id.name(), x, line_gen.next())?;
            let info = format!(
                " {} lvl:{}",
                hero.class().to_string(),
                hero.stats().level().value()
            );
            gfx.draw_text(info, x, line_gen.next())?;
        }

        Ok(())
    }
}
