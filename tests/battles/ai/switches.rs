use super::*;

fn battle(reserve: Mon, seed: u32) -> Result<Battle> {
    Battle::builder(mon(CHARIZARD, [SPLASH]), [mon(PARASECT, [TACKLE]), reserve])
        .trainer(trainer::CAL)
        .seed(seed)
        .start()
}

#[test]
#[ignore = "The switch score uses old type data. See docs/regressions.md."]
fn switches_out_of_a_double_weakness_for_a_resistant_target() -> Result<()> {
    let mut b = battle(mon(GOLEM, [ROCK_SLIDE]), 1)?;
    decision(&mut b, switch(2))?;
    Ok(())
}

#[test]
fn an_equally_weak_reserve_stays_on_the_bench() -> Result<()> {
    let mut b = battle(mon(PARASECT, [TACKLE]), 1)?;
    decision(&mut b, TACKLE)?;
    Ok(())
}

#[test]
fn the_trainer_uses_a_live_reserve_after_a_knockout() -> Result<()> {
    let mut b = Battle::new(
        mon(MEW, [QUICK_ATTACK]),
        [mon(EEVEE, [SPLASH]).hp(1), mon(MAGIKARP, [SPLASH])],
    )?;
    b.turn(QUICK_ATTACK, Auto)?;
    assert_eq!(b.opponent().slot, 2);
    Ok(())
}

#[test]
fn no_reserve_ends_the_battle() -> Result<()> {
    let mut b = Battle::new(mon(MEW, [QUICK_ATTACK]), mon(EEVEE, [SPLASH]).hp(1))?;
    b.turn(QUICK_ATTACK, Auto)?;
    assert_eq!(b.state().outcome, Outcome::Won);
    Ok(())
}

#[test]
fn the_trainer_can_decline_the_same_switch() -> Result<()> {
    let mut b = optional_switch()?;
    b.ai_switch_rolls([255]);
    decision(&mut b, EARTHQUAKE)
}

fn optional_switch() -> Result<Battle> {
    Battle::builder(
        mon(GYARADOS, [SPLASH]),
        [mon(DIGLETT, [EARTHQUAKE]), mon(PIKACHU, [THUNDER])],
    )
    .trainer(trainer::CAL)
    .start()
}

#[test]
fn the_trainer_can_accept_a_better_matchup() -> Result<()> {
    let mut b = optional_switch()?;
    b.ai_switch_rolls([64]);
    decision(&mut b, switch(2))
}

// Both reserves know the same attack. Only the defensive matchup changes.
fn replacement(user: Species, attack: Move, slots: [Species; 2], expected: Species) -> Result<()> {
    let mut b = Battle::new(
        mon(user, [attack]),
        [
            mon(EEVEE, [TACKLE]).hp(1),
            mon(slots[0], [TACKLE]),
            mon(slots[1], [TACKLE]),
        ],
    )?;
    b.turn(attack, Auto)?;
    assert!(b.party(Opponent, 1)?.fainted());
    assert_eq!(b.opponent().species, expected);
    Ok(())
}

#[test]
fn fire_selects_resistant_golem_in_slot_two() -> Result<()> {
    replacement(CHARMANDER, EMBER, [GOLEM, PARASECT], GOLEM)
}

#[test]
#[ignore = "The switch score uses old type data. See docs/regressions.md."]
fn fire_selects_resistant_golem_in_slot_three() -> Result<()> {
    replacement(CHARMANDER, EMBER, [PARASECT, GOLEM], GOLEM)
}

#[test]
fn water_selects_resistant_parasect_in_slot_two() -> Result<()> {
    replacement(SQUIRTLE, WATER_GUN, [PARASECT, GOLEM], PARASECT)
}

#[test]
#[ignore = "The switch score uses old type data. See docs/regressions.md."]
fn water_selects_resistant_parasect_in_slot_three() -> Result<()> {
    replacement(SQUIRTLE, WATER_GUN, [GOLEM, PARASECT], PARASECT)
}

#[test]
fn a_different_roll_lets_parasect_stay_in() -> Result<()> {
    let mut b = battle(mon(GOLEM, [ROCK_SLIDE]), 2)?;
    decision(&mut b, TACKLE)
}
