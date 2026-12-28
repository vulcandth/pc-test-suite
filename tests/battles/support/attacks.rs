use pc_test_suite::prelude::*;

pub(crate) enum Power {
    Physical(u32),
    Special(u32),
    SpecialAgainstDefense(u32),
}

pub(crate) use Power::{Physical, Special, SpecialAgainstDefense};

// Raichu has no type bonus for these attacks. No Guard removes the accuracy check.
// Squirtle takes neutral damage from the two types that interact with Normal.
fn neutral(attack: Move) -> Result<Battle> {
    let target = match attack {
        KARATE_CHOP | STRENGTH | CROSS_CHOP | SHADOW_CLAW | AURA_SPHERE | MACH_PUNCH => SQUIRTLE,
        _ => EEVEE,
    };
    Battle::new(
        mon(RAICHU, [attack]).ability(ability::NO_GUARD),
        mon(target, [SPLASH]),
    )
}

/// This calculation applies only to a neutral hit with no other damage changes.
/// The game does not supply the expected move power or category.
pub(crate) fn check_power(attack: Move, category: Power, roll: u8) -> Result<()> {
    let mut b = neutral(attack)?;
    check_damage(&mut b, attack, SPLASH, category, 1, roll)
}

pub(crate) fn check_hit(
    b: &mut Battle,
    attack: Move,
    response: Move,
    category: Power,
    multiplier: u32,
) -> Result<()> {
    check_damage(b, attack, response, category, multiplier, 15)
}

fn check_damage(
    b: &mut Battle,
    attack: Move,
    response: Move,
    category: Power,
    multiplier: u32,
    roll: u8,
) -> Result<()> {
    let user = b.player();
    let foe = b.opponent();
    let (power, offense, defense) = match category {
        Physical(power) => (power, user.attack, foe.defense),
        Special(power) => (power, user.sp_attack, foe.sp_defense),
        SpecialAgainstDefense(power) => (power, user.sp_attack, foe.defense),
    };
    let factor = 2 * u32::from(user.level) / 5 + 2;
    let base = factor * power * u32::from(offense) / u32::from(defense) / 50 + 2;
    let expected = base * multiplier * (85 + u32::from(roll)) / 100;
    assert!(expected < u32::from(foe.hp));
    b.roll_in(24, 23);
    // Reversal has no random damage variation.
    if attack != REVERSAL {
        b.roll_in(16, roll);
    }
    let t = b.turn(attack, response)?;
    assert_eq!(
        u32::from(t.before.opponent.hp - t.before_residual.opponent.hp),
        expected
    );
    Ok(())
}

pub(crate) fn check_critical(attack: Move, roll: u8, critical: bool) -> Result<()> {
    let mut b = neutral(attack)?;
    let t = b.roll_in(24, roll).turn(attack, SPLASH)?;
    assert!(b.opponent().hp < b.opponent().max_hp);
    assert_eq!(t.messages.has("A critical hit!"), critical);
    Ok(())
}

pub(crate) fn check_accuracy(attack: Move, roll: u8, hits: bool) -> Result<()> {
    let mut b = Battle::new(
        mon(RAICHU, [attack]).ability(ability::STATIC),
        mon(EEVEE, [SPLASH]),
    )?;
    b.roll_in(100, roll).turn(attack, SPLASH)?;
    assert_eq!(b.opponent().hp < b.opponent().max_hp, hits);
    Ok(())
}

pub(crate) fn protected(attack: Move) -> Result<()> {
    let mut b = Battle::new(mon(RAICHU, [attack]), mon(EEVEE, [PROTECT]))?;
    b.turn(attack, PROTECT)?;
    assert_eq!(b.opponent().hp, b.opponent().max_hp);
    Ok(())
}
