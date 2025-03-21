use crate::app::game::common::attack::attack_kind::AttackKind;
use crate::app::game::common::attack::attacker::{Attackable, Attacker};
use crate::utils::SimpleRand;

pub mod attack_kind;
pub mod attacker;
pub mod damage;

pub fn attack(
    from: &mut dyn Attacker,
    to: &mut dyn Attackable,
    kind: AttackKind,
    random: &mut SimpleRand
) -> Option<AttackKind> {
    let target_position = to.position();
    let damage = from.attack(target_position, kind, random);

    if let Some(damage) = damage {
        to.suffer(damage);
        Some(damage.kind())
    } else {
        None
    }
}
