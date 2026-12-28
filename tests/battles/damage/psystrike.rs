use super::*;

// Gyarados has 80 Special Attack. Snorlax has 85 Defense and 130 Special Defense.
// Psystrike has 100 power. The neutral hit uses 22 × 100 × 80 / 85 / 50 + 2.
fn strike(side: Side, stat: Stat, stage: i8, expected: u16) -> Result<()> {
    let mut b = Battle::builder(
        mon(GYARADOS, [PSYSTRIKE]).ability(ability::MOXIE),
        mon(SNORLAX, [SPLASH]),
    )
    .stage(side, stat, stage)
    .start()?;
    let t = b.roll_in(24, 23).roll_in(16, 15).turn(PSYSTRIKE, SPLASH)?;
    assert_eq!(t.before.opponent.hp - t.after.opponent.hp, expected);
    Ok(())
}

#[test]
fn the_special_attack_boost_applies() -> Result<()> {
    strike(Player, SpAttack, 2, 84)
}

#[test]
fn the_attack_boost_has_no_effect() -> Result<()> {
    strike(Player, Attack, 2, 43)
}

#[test]
fn the_defense_boost_applies() -> Result<()> {
    strike(Opponent, Defense, 2, 22)
}

#[test]
fn the_special_defense_boost_has_no_effect() -> Result<()> {
    strike(Opponent, SpDefense, 2, 43)
}

#[test]
fn a_defense_drop_increases_damage() -> Result<()> {
    strike(Opponent, Defense, -2, 84)
}

#[test]
fn a_special_defense_drop_does_not_increase_damage() -> Result<()> {
    strike(Opponent, SpDefense, -2, 43)
}
