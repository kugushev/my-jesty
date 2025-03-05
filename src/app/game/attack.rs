use crate::app::game::attack::attack_kind::AttackKind;
use crate::app::game::attack::attacker::{Attackable, Attacker};

pub mod attack_kind;
pub mod attacker;
pub mod damage;

pub fn attack(
    from: &mut dyn Attacker,
    to: &mut dyn Attackable,
    kind: AttackKind,
) -> Option<AttackKind> {
    let target_position = to.position();
    let damage = from.attack(target_position, kind);

    if let Some(damage) = damage {
        to.suffer(damage);
        Some(damage.kind())
    } else {
        None
    }
}
