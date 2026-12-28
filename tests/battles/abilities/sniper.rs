use crate::support::Damage;
use pc_test_suite::prelude::*;
use std::cmp::Ordering::{Equal, Greater};

fn attack() -> Damage {
    Damage::new(mon(OCTILLERY, [TACKLE]), mon(SNORLAX, [SPLASH]), TACKLE)
}

#[test]
fn raises_critical_hit_damage() -> Result<()> {
    attack()
        .critical()
        .compare(Player, ability::SNIPER, ability::SUCTION_CUPS, Greater)
}

#[test]
fn ordinary_hit_gets_no_boost() -> Result<()> {
    attack().compare(Player, ability::SNIPER, ability::SUCTION_CUPS, Equal)
}
