use pc_test_suite::prelude::*;

pub(crate) fn against_evasion(attack: Move) -> Result<Battle> {
    let mut b = Battle::new(
        mon(MEW, [SPLASH, attack])
            .level(36)
            .ability(ability::MAGIC_GUARD),
        mon(EEVEE, [DOUBLE_TEAM, THUNDER_WAVE]),
    )?;
    b.turn(SPLASH, DOUBLE_TEAM)?;
    assert_eq!(b.opponent().stage(Evasion), 1);
    // If the attack skips the accuracy check, Thunder Wave uses the value 99.
    let t = b.roll_in(100, 99).turn(attack, THUNDER_WAVE)?;
    assert_eq!(t.first, Player);
    Ok(b)
}

pub(crate) fn multiple_hits(attack: Move, roll: u8) -> Result<Battle> {
    let mut b = Battle::new(
        mon(MACHOP, [attack]).ability(ability::NO_GUARD),
        mon(SNORLAX, [SPLASH]),
    )?;
    b.roll_in(6, roll).turn(attack, SPLASH)?;
    assert!(b.opponent().hp > 0 && b.opponent().hp < b.opponent().max_hp);
    Ok(b)
}

pub(crate) fn priority(attack: Move, response: Move, first: Side) -> Result<()> {
    let mut b = Battle::new(
        mon(SNORLAX, [attack]),
        mon(JOLTEON, [response]).ability(ability::VOLT_ABSORB),
    )?;
    assert!(b.player().speed < b.opponent().speed);
    assert_eq!(b.turn(attack, response)?.first, first);
    Ok(())
}

pub(crate) fn drain(attack: Move, ability: Ability) -> Result<Battle> {
    let mut b = Battle::new(
        mon(MEW, [attack]).hp(90),
        mon(TENTACOOL, [SPLASH]).ability(ability),
    )?;
    b.roll_in(24, 23).roll_in(16, 15).turn(attack, SPLASH)?;
    assert!(b.opponent().hp > 0 && b.opponent().hp < b.opponent().max_hp);
    Ok(b)
}

pub(crate) fn recoil(attack: Move, ability: Ability) -> Result<Battle> {
    let mut b = Battle::new(
        mon(AERODACTYL, [attack]).ability(ability),
        mon(SNORLAX, [SPLASH]),
    )?;
    b.roll_in(24, 23)
        .roll_in(16, 15)
        .roll_in(100, 0)
        .turn(attack, SPLASH)?;
    assert!(b.opponent().hp > 0 && b.opponent().hp < b.opponent().max_hp);
    Ok(b)
}

/// Eevee acts first. The new condition has no effect on its action in this turn.
pub(crate) fn status_roll(attack: Move, roll: u8) -> Result<Battle> {
    let mut b = Battle::new(mon(SNORLAX, [attack]), mon(EEVEE, [SPLASH]))?;
    let t = b.roll_in(100, roll).turn(attack, SPLASH)?;
    assert_eq!(t.first, Opponent);
    Ok(b)
}

pub(crate) fn check_stage(action: Move, stat: Stat, expected: i8) -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [action]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(action, SPLASH)?;
    assert_eq!(b.player().stage(stat), expected);
    Ok(())
}

/// A successful trap must cause direct damage before the end of the turn.
pub(crate) fn trap(attack: Move, roll: u8) -> Result<(Battle, pc_test_suite::Turn)> {
    let mut b = Battle::new(
        mon(RAICHU, [attack, SPLASH]).ability(ability::STATIC),
        [
            mon(EEVEE, [SPLASH]).ability(ability::ADAPTABILITY),
            mon(SNORLAX, [SPLASH]),
        ],
    )?;
    let t = b.roll_in(100, roll).turn(attack, SPLASH)?;
    assert_eq!(
        t.before_residual.opponent.hp < t.before.opponent.hp,
        roll < 90
    );
    Ok((b, t))
}

/// Use 0 for two turns and 1 for three turns.
pub(crate) fn rampage(attack: Move, length_roll: u8) -> Result<Battle> {
    let mut b = Battle::new(
        mon(MACHOP, [attack, SPLASH])
            .ability(ability::NO_GUARD)
            .level(30),
        mon(SNORLAX, [SPLASH]),
    )?;
    b.rolls([length_roll]).turn(attack, SPLASH)?;
    assert!(b.opponent().hp < b.opponent().max_hp);
    Ok(b)
}
