use crate::app::game::core::attack::attack_kind::AttackKind;
use crate::app::game::core::attack::attacker::{Attackable, Attacker};
use crate::app::game::core::attack::damage::DamageKind;
use crate::app::game::encounter::encounter_context::EncounterContext;
use crate::utils::SimpleRand;
use alloc::format;

pub mod attack_kind;
pub mod attacker;
pub mod damage;

pub fn attack(
    from: &mut dyn Attacker,
    to: &mut dyn Attackable,
    kind: AttackKind,
    random: &mut SimpleRand,
    enc_ctx: &mut EncounterContext,
) -> Option<AttackKind> {
    let target_position = to.position();
    let damage = from.attack(target_position, kind, random);

    if let Some(damage) = damage {
        let applied_damage = to.suffer(damage);

        let crit_msg = match damage.damage_kind() {
            DamageKind::Regular => "",
            DamageKind::Critical => "CRITICAL",
            DamageKind::Unluck => "UNLUCK",
        };
        enc_ctx.log(format!(
            "{from} does {kind} to {to}. {} {crit_msg} damage, reduced to {applied_damage}",
            damage.amount()
        ));

        enc_ctx.request_popup(format!("{}", damage.amount()), target_position);

        Some(damage.attack_kind())
    } else {
        enc_ctx.log(format!("{from} missed to {to}"));
        None
    }
}
