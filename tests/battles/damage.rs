mod chance;
mod critical;
mod life_orb;
mod psystrike;
mod rolls;
mod same_type;

use pc_test_suite::prelude::*;

#[test]
fn first_hit_is_visible_before_the_slower_target_recovers() -> Result<()> {
    let mut b = Battle::new(mon(CHARMANDER, [DRAGON_RAGE]), mon(SNORLAX, [RECOVER]))?;
    let t = b.turn(DRAGON_RAGE, RECOVER)?;
    assert_eq!(t.before.opponent.hp - t.after_first.opponent.hp, 40);
    Ok(())
}
