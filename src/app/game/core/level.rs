use crate::app::game::core::heroes_info::HeroesInfo;

#[derive(Copy, Clone, Debug)]
pub struct Level(u32);

impl Level {
    pub fn new(level: u32) -> Level {
        Level(level)
    }

    pub fn first() -> Level {
        Level(1)
    }

    pub fn lowest(heroes: &HeroesInfo) -> Level {
        let min_level = heroes
            .heroes()
            .values()
            .map(|h| h.stats().level().value())
            .min()
            .expect("Heroes info not found for min");
        Level(min_level)
    }

    pub fn highest(heroes: &HeroesInfo) -> Level {
        let min_level = heroes
            .heroes()
            .values()
            .map(|h| h.stats().level().value())
            .max()
            .expect("Heroes info not found for max");
        Level(min_level)
    }

    pub fn value(&self) -> u32 {
        self.0
    }

    pub fn increment(self) -> Self {
        Level(self.0 + 1)
    }
}
