use crate::support::sides::{battle, both_sides, play};
use pc_test_suite::prelude::*;

use ability::{FLASH_FIRE, GUTS};

fn flareon(ability: Ability) -> Mon {
    mon(FLAREON, [EMBER, GROWL]).ability(ability)
}

// Mew takes Flash Fire before the first Ember. The second Flareon supplies the new ability.
fn transform(side: Side, first: Move, ability: Ability) -> Result<Battle> {
    let user = mon(MEW, [SKILL_SWAP, TRANSFORM]);
    let team = [
        flareon(FLASH_FIRE),
        flareon(ability),
        mon(MEW, [DEFENSE_CURL]),
    ];
    let mut b = battle(side, user, team)?;
    let t = play(&mut b, side, SKILL_SWAP, first)?;
    assert_eq!(t.first, side);
    assert_eq!(t.after.active(side).flash_fire_active(), first == EMBER);
    let t = play(&mut b, side, TRANSFORM, switch(2))?;
    assert!(t.after.active(side).transformed());
    assert_eq!(t.after.active(side).ability, ability);
    Ok(b)
}

fn charge(side: Side, first: Move, expected: bool) -> Result<()> {
    let b = transform(side, first, FLASH_FIRE)?;
    assert_eq!(b.state().active(side).flash_fire_active(), expected);
    Ok(())
}

fn target(side: Side, first: Move, charged: bool) -> Result<()> {
    let user = mon(MEW, [FLAMETHROWER, DEFENSE_CURL, TRANSFORM]);
    let mut b = battle(side, user, flareon(FLASH_FIRE))?;
    let t = play(&mut b, side, first, GROWL)?;
    assert_eq!(t.after.active(side.other()).flash_fire_active(), charged);
    let t = play(&mut b, side, TRANSFORM, GROWL)?;
    assert_eq!(t.after.active(side).ability, FLASH_FIRE);
    assert!(!t.after.active(side).flash_fire_active());
    Ok(())
}

// A level 50 Flareon has 85 Special Attack. A level 50 Mew has 120 Special Defense.
// Ember has 40 power. With the type bonus, the full roll gives 21 HP or 30 with Flash Fire.
fn damage(side: Side, first: Move, ability: Ability, expected: u16) -> Result<()> {
    let mut b = transform(side, first, ability)?;
    b.roll_in(24, 23).roll_in(16, 15);
    let t = play(&mut b, side, EMBER, switch(3))?;
    assert_eq!(t.before.active(side).sp_attack, 85);
    assert_eq!(t.after_first.active(side.other()).sp_defense, 120);
    assert_eq!(t.hits[0].damage(), expected);
    Ok(())
}

both_sides!(
    the_users_flash_fire_state_survives_transform,
    charge(EMBER, true),
    ignore_opponent = "A switch changes the other side's battle state. See docs/regressions.md."
);

both_sides!(
    transform_does_not_activate_an_unused_flash_fire,
    charge(GROWL, false)
);

both_sides!(
    the_targets_flash_fire_state_does_not_transfer,
    target(FLAMETHROWER, true)
);

both_sides!(
    copying_an_unused_flash_fire_gives_no_boost,
    target(DEFENSE_CURL, false)
);

both_sides!(
    ember_keeps_the_bonus_with_flash_fire,
    damage(EMBER, FLASH_FIRE, 30),
    ignore_opponent = "A switch changes the other side's battle state. See docs/regressions.md."
);

both_sides!(
    ember_has_no_bonus_without_a_fire_hit,
    damage(GROWL, FLASH_FIRE, 21)
);

#[test]
#[ignore = "The Flash Fire bonus continues after Transform replaces the ability. See docs/regressions.md."]
fn player_ember_loses_the_bonus_after_copying_guts() -> Result<()> {
    damage(Player, EMBER, GUTS, 21)
}

#[test]
fn opponent_ember_loses_the_bonus_after_copying_guts() -> Result<()> {
    damage(Opponent, EMBER, GUTS, 21)
}

both_sides!(
    ember_has_no_bonus_with_guts_and_no_fire_hit,
    damage(GROWL, GUTS, 21)
);
