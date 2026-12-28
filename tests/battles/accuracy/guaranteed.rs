use super::*;
use ability::{GUTS, NO_GUARD};

// These moves skip the roll, even with the largest accuracy drop and an evasion item.
fn sure(movement: Move, protect: bool) -> Result<()> {
    let choice = if protect { PROTECT } else { SPLASH };
    let mut b = Battle::builder(
        mon(MEW, [movement]),
        mon(SNORLAX, [choice]).item(item::BRIGHTPOWDER),
    )
    .stage(Player, Accuracy, -6)
    .start()?;
    let t = b.turn(movement, choice)?;
    assert!(t.accuracy_checks.is_empty());
    assert_eq!(t.after.opponent.hp < t.before.opponent.hp, !protect);
    Ok(())
}

#[test]
fn aerial_ace_hits_without_a_roll() -> Result<()> {
    sure(AERIAL_ACE, false)
}

#[test]
fn protect_stops_aerial_ace() -> Result<()> {
    sure(AERIAL_ACE, true)
}

#[test]
fn swift_hits_without_a_roll() -> Result<()> {
    sure(SWIFT, false)
}

#[test]
fn protect_stops_swift() -> Result<()> {
    sure(SWIFT, true)
}

#[test]
fn feint_attack_hits_without_a_roll() -> Result<()> {
    sure(FEINT_ATTACK, false)
}

#[test]
fn protect_stops_feint_attack() -> Result<()> {
    sure(FEINT_ATTACK, true)
}

#[test]
fn aura_sphere_hits_without_a_roll() -> Result<()> {
    sure(AURA_SPHERE, false)
}

#[test]
fn protect_stops_aura_sphere() -> Result<()> {
    sure(AURA_SPHERE, true)
}

#[test]
fn disarm_voice_hits_without_a_roll() -> Result<()> {
    sure(DISARM_VOICE, false)
}

#[test]
fn protect_stops_disarm_voice() -> Result<()> {
    sure(DISARM_VOICE, true)
}

fn guard(
    attacker: Ability,
    defender: Ability,
    choice: Move,
    roll: Option<u8>,
    hit: bool,
) -> Result<()> {
    let mut b = Battle::builder(
        mon(MACHOP, [FOCUS_BLAST]).ability(attacker),
        mon(MACHOKE, [choice]).ability(defender),
    )
    .stage(Player, Accuracy, -6)
    .start()?;
    if let Some(value) = roll {
        b.accuracy_roll(Player, value);
    }
    let t = b.turn(FOCUS_BLAST, choice)?;
    assert_eq!(t.accuracy_checks.len(), usize::from(roll.is_some()));
    assert_eq!(t.after.opponent.hp < t.before.opponent.hp, hit);
    Ok(())
}

#[test]
fn the_attacker_can_supply_no_guard() -> Result<()> {
    guard(NO_GUARD, GUTS, SPLASH, None, true)
}

#[test]
fn the_target_can_supply_no_guard() -> Result<()> {
    guard(GUTS, NO_GUARD, SPLASH, None, true)
}

#[test]
fn no_guard_on_both_sides_still_skips_the_roll() -> Result<()> {
    guard(NO_GUARD, NO_GUARD, SPLASH, None, true)
}

#[test]
fn without_no_guard_the_last_hit_uses_a_roll() -> Result<()> {
    guard(GUTS, GUTS, SPLASH, Some(22), true)
}

#[test]
fn without_no_guard_the_first_miss_uses_a_roll() -> Result<()> {
    guard(GUTS, GUTS, SPLASH, Some(23), false)
}

#[test]
fn protect_blocks_no_guard_on_the_attacker() -> Result<()> {
    guard(NO_GUARD, GUTS, PROTECT, None, false)
}

#[test]
fn protect_blocks_no_guard_on_the_target() -> Result<()> {
    guard(GUTS, NO_GUARD, PROTECT, None, false)
}

fn pursuit(switches: bool) -> Result<()> {
    let mut b = Battle::builder(
        mon(MEW, [PURSUIT]),
        [mon(SNORLAX, [SPLASH]), mon(EEVEE, [SPLASH])],
    )
    .stage(Player, Accuracy, -6)
    .start()?;
    let t = if switches {
        b.turn(PURSUIT, switch(2))?
    } else {
        b.accuracy_roll(Player, 99).turn(PURSUIT, SPLASH)?
    };
    assert_eq!(t.accuracy_checks.is_empty(), switches);
    assert_eq!(b.party(Opponent, 1)?.hp < t.before.opponent.hp, switches);
    Ok(())
}

#[test]
fn pursuit_skips_the_roll_on_a_switch() -> Result<()> {
    pursuit(true)
}

#[test]
fn pursuit_can_miss_a_target_that_stays() -> Result<()> {
    pursuit(false)
}

fn counter(movement: Move, incoming: Move, hit: bool) -> Result<()> {
    let mut b = Battle::builder(mon(SNORLAX, [movement]), mon(EEVEE, [incoming]))
        .stage(Player, Accuracy, -6)
        .start()?;
    let t = b.accuracy_roll(Opponent, 99).turn(movement, incoming)?;
    assert_eq!(
        t.accuracy_checks,
        [AccuracyCheck {
            user: Opponent,
            movement: incoming,
            limit: 100,
            roll: 99
        }]
    );
    assert!(t.after.player.hp < t.before.player.hp);
    assert_eq!(t.after.opponent.hp < t.before.opponent.hp, hit);
    Ok(())
}

#[test]
fn counter_skips_the_roll_after_a_physical_hit() -> Result<()> {
    counter(COUNTER, TACKLE, true)
}

#[test]
fn counter_fails_after_a_special_hit() -> Result<()> {
    counter(COUNTER, WATER_GUN, false)
}

#[test]
fn mirror_coat_skips_the_roll_after_a_special_hit() -> Result<()> {
    counter(MIRROR_COAT, WATER_GUN, true)
}

#[test]
fn mirror_coat_fails_after_a_physical_hit() -> Result<()> {
    counter(MIRROR_COAT, TACKLE, false)
}

fn roar(ability: Ability, slot: u8) -> Result<()> {
    let mut b = Battle::builder(
        mon(EEVEE, [ROAR]),
        [
            mon(OCTILLERY, [SPLASH]).ability(ability),
            mon(SNORLAX, [SPLASH]),
        ],
    )
    .stage(Player, Accuracy, -6)
    .start()?;
    let t = b.turn(ROAR, SPLASH)?;
    assert!(t.accuracy_checks.is_empty());
    assert_eq!(t.after.opponent.slot, slot);
    Ok(())
}

#[test]
fn roar_skips_the_accuracy_check() -> Result<()> {
    roar(ability::SNIPER, 2)
}

#[test]
fn suction_cups_still_blocks_roar() -> Result<()> {
    roar(ability::SUCTION_CUPS, 1)
}

#[test]
fn struggle_skips_the_accuracy_check() -> Result<()> {
    let mut b = Battle::builder(mon(EEVEE, [TACKLE]).pp(TACKLE, 0), mon(SNORLAX, [SPLASH]))
        .stage(Player, Accuracy, -6)
        .start()?;
    let t = b.turn(STRUGGLE, SPLASH)?;
    assert!(t.accuracy_checks.is_empty());
    assert!(t.after.opponent.hp < t.before.opponent.hp);
    Ok(())
}

#[test]
fn the_last_pp_still_requires_an_accuracy_check() -> Result<()> {
    let mut b = Battle::builder(mon(EEVEE, [TACKLE]).pp(TACKLE, 1), mon(SNORLAX, [SPLASH]))
        .stage(Player, Accuracy, -6)
        .start()?;
    let t = b.accuracy_roll(Player, 99).turn(TACKLE, SPLASH)?;
    assert_eq!(t.accuracy_checks[0].limit, 33);
    assert_eq!(t.after.opponent.hp, t.before.opponent.hp);
    Ok(())
}

#[test]
fn no_guard_does_not_remove_a_type_immunity() -> Result<()> {
    let mut b = Battle::new(
        mon(MACHOP, [TACKLE]).ability(NO_GUARD),
        mon(GASTLY, [SPLASH]),
    )?;
    let t = b.turn(TACKLE, SPLASH)?;
    assert!(t.accuracy_checks.is_empty());
    assert_eq!(t.after.opponent.hp, t.before.opponent.hp);
    Ok(())
}

#[test]
fn the_same_attack_hits_a_normal_target() -> Result<()> {
    let mut b = Battle::new(
        mon(MACHOP, [TACKLE]).ability(NO_GUARD),
        mon(EEVEE, [SPLASH]),
    )?;
    let t = b.turn(TACKLE, SPLASH)?;
    assert!(t.accuracy_checks.is_empty());
    assert!(t.after.opponent.hp < t.before.opponent.hp);
    Ok(())
}
