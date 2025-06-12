use core::fmt::{Display, Formatter};

#[derive(Copy, Clone)]
pub enum SkillEffectValue {
    // Nothing,
    SmallDamage,
    MediumDamage,
    CriticalDamage,
    SmallHeal,
    // MediumHeal,
    // CriticalHeal,
}

impl Display for SkillEffectValue {
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        match self {
            SkillEffectValue::SmallDamage => write!(f, "Small Damage"),
            SkillEffectValue::MediumDamage => write!(f, "Medium Damage"),
            SkillEffectValue::CriticalDamage => write!(f, "Critical Damage"),
            SkillEffectValue::SmallHeal => write!(f, "Small Heal"),
        }
    }
}