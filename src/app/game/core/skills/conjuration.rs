
#[derive(Clone)]
pub struct Conjuration {
    name: &'static str,
    description: &'static str,
}

impl Conjuration {
    pub fn hp_potion() -> Conjuration {
        Conjuration {
            name: "HP Potion",
            description: "Conjure HP Potion and drop it to the battlefield.\nHeroes consider HP Potions as very attractive and prefer to take it as soon as possible.\n Heroes drinks potions on they own and it restores the full amount of HP",
        }
    }

    pub fn name(&self) -> &'static str {
        &self.name
    }

    pub fn description(&self) -> &'static str {
        &self.description
    }
}
