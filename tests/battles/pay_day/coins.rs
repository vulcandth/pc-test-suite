use crate::support::sides::{battle, both_sides, builder, play};
use pc_test_suite::prelude::*;

fn user(level: u8) -> Mon {
    mon(MEW, [PAY_DAY, TACKLE, SPLASH]).level(level)
}

fn victim() -> Mon {
    mon(SNORLAX, [SPLASH]).level(100)
}

fn scattering(side: Side, level: u8, expected: u32) -> Result<()> {
    let mut b = battle(side, user(level), victim())?;
    let wallet = b.money()?;
    let t = play(&mut b, side, PAY_DAY, SPLASH)?;
    assert!(t.hits[0].damage() > 0);
    assert_eq!(b.pay_day_money()?, expected);
    assert_eq!(b.money()?, wallet);
    Ok(())
}

fn consecutive(side: Side, choice: Move, expected: u32) -> Result<()> {
    let mut b = battle(side, user(30), victim())?;
    play(&mut b, side, PAY_DAY, SPLASH)?;
    assert_eq!(b.pay_day_money()?, 150);
    play(&mut b, side, choice, SPLASH)?;
    assert_eq!(b.pay_day_money()?, expected);
    Ok(())
}

fn both(side: Side, response: Move, expected: u32) -> Result<()> {
    let mut b = battle(side, user(30), user(40))?;
    let t = play(&mut b, side, PAY_DAY, response)?;
    assert_eq!(t.hits.len(), if response == PAY_DAY { 2 } else { 1 });
    assert_eq!(b.pay_day_money()?, expected);
    Ok(())
}

fn immunity(side: Side, species: Species, expected: u32) -> Result<()> {
    let mut b = battle(side, user(30), mon(species, [SPLASH]))?;
    let t = play(&mut b, side, PAY_DAY, SPLASH)?;
    assert_eq!(t.hits.is_empty(), expected == 0);
    assert_eq!(b.pay_day_money()?, expected);
    Ok(())
}

fn message(side: Side, response: Move, scattered: bool) -> Result<()> {
    let mut b = battle(side, user(30), mon(JOLTEON, [response]))?;
    let t = play(&mut b, side, PAY_DAY, response)?;
    assert_eq!(t.messages.has("Coins scattered everywhere!"), scattered);
    Ok(())
}

fn accuracy(side: Side, roll: u8, expected: u32) -> Result<()> {
    let mut b = builder(side, user(30), victim())
        .stage(side, Accuracy, -1)
        .start()?;
    b.accuracy_roll(side, roll);
    let t = play(&mut b, side, PAY_DAY, SPLASH)?;
    assert_eq!(t.hits.is_empty(), expected == 0);
    assert_eq!(b.pay_day_money()?, expected);
    Ok(())
}

fn substitute(side: Side, level: u8, breaks: bool) -> Result<()> {
    let user = user(level).item(item::LAGGING_TAIL);
    let mut b = battle(side, user, mon(JOLTEON, [SUBSTITUTE]))?;
    b.roll_in(24, 23).roll_in(16, 15);
    let t = play(&mut b, side, PAY_DAY, SUBSTITUTE)?;
    assert!(t.hits[0].hit_substitute);
    assert_eq!(t.after.active(side.other()).behind_substitute(), !breaks);
    assert_eq!(b.pay_day_money()?, 0);
    Ok(())
}

fn infiltrator(side: Side, ability: Ability, expected: u32) -> Result<()> {
    let user = mon(CROBAT, [PAY_DAY]).ability(ability).level(30);
    let mut b = battle(side, user, mon(JOLTEON, [SUBSTITUTE]))?;
    let t = play(&mut b, side, PAY_DAY, SUBSTITUTE)?;
    assert!(t.after_first.active(side.other()).behind_substitute());
    assert_eq!(t.hits[0].hit_substitute, expected == 0);
    assert_eq!(b.pay_day_money()?, expected);
    Ok(())
}

// Pay Day has no secondary effect. Sheer Force cannot increase its power.
fn force(side: Side, ability: Ability) -> Result<()> {
    let user = mon(KRABBY, [PAY_DAY]).ability(ability);
    let mut b = battle(side, user, mon(MEW, [SPLASH]))?;
    b.roll_in(24, 23).roll_in(16, 15);
    let t = play(&mut b, side, PAY_DAY, SPLASH)?;
    let attack = u32::from(t.before.active(side).attack);
    let defense = u32::from(t.before.active(side.other()).defense);
    let expected = 22 * 40 * attack / defense / 50 + 2;
    assert_eq!(u32::from(t.hits[0].damage()), expected);
    Ok(())
}

fn force_coins(side: Side, ability: Ability) -> Result<()> {
    let user = mon(KRABBY, [PAY_DAY]).ability(ability);
    let mut b = battle(side, user, victim())?;
    play(&mut b, side, PAY_DAY, SPLASH)?;
    assert_eq!(b.pay_day_money()?, 250);
    Ok(())
}

fn dust(side: Side, ability: Ability) -> Result<()> {
    let mut b = battle(side, user(30), mon(VENOMOTH, [SPLASH]).ability(ability))?;
    play(&mut b, side, PAY_DAY, SPLASH)?;
    assert_eq!(b.pay_day_money()?, 150);
    Ok(())
}

both_sides!(level_51_adds_255, scattering(51, 255));

both_sides!(level_52_carries_into_the_next_byte, scattering(52, 260));

both_sides!(level_one_adds_five, scattering(1, 5));

both_sides!(level_100_adds_500, scattering(100, 500));

both_sides!(two_hits_add_two_amounts, consecutive(PAY_DAY, 300));

both_sides!(tackle_keeps_the_first_amount, consecutive(TACKLE, 150));

both_sides!(both_sides_add_their_own_amounts, both(PAY_DAY, 350));

both_sides!(only_one_side_adds_coins_against_splash, both(SPLASH, 150));

both_sides!(a_ghost_prevents_the_payment, immunity(GASTLY, 0));

both_sides!(a_normal_hit_adds_coins, immunity(EEVEE, 150));

both_sides!(a_hit_shows_the_coin_message, message(SPLASH, true));

both_sides!(protect_prevents_the_coin_message, message(PROTECT, false));

both_sides!(a_miss_gives_no_coins, accuracy(99, 0));

both_sides!(a_hit_with_reduced_accuracy_gives_coins, accuracy(0, 150));

#[test]
#[ignore = "Pay Day adds coins when the substitute breaks. See docs/regressions.md."]
fn player_breaking_a_substitute_gives_no_coins() -> Result<()> {
    substitute(Player, 100, true)
}

#[test]
#[ignore = "Pay Day adds coins when the substitute breaks. See docs/regressions.md."]
fn opponent_breaking_a_substitute_gives_no_coins() -> Result<()> {
    substitute(Opponent, 100, true)
}

both_sides!(a_surviving_substitute_gives_no_coins, substitute(30, false));

both_sides!(
    infiltrator_adds_coins_through_a_substitute,
    infiltrator(ability::INFILTRATOR, 150)
);

both_sides!(
    inner_focus_cannot_bypass_a_substitute,
    infiltrator(ability::INNER_FOCUS, 0)
);

both_sides!(
    sheer_force_does_not_boost_damage,
    force(ability::SHEER_FORCE)
);

both_sides!(
    hyper_cutter_gives_the_base_damage,
    force(ability::HYPER_CUTTER)
);

both_sides!(
    sheer_force_does_not_remove_the_coins,
    force_coins(ability::SHEER_FORCE)
);

both_sides!(
    hyper_cutter_keeps_the_coins,
    force_coins(ability::HYPER_CUTTER)
);

both_sides!(
    shield_dust_does_not_remove_the_coins,
    dust(ability::SHIELD_DUST)
);

both_sides!(tinted_lens_keeps_the_coins, dust(ability::TINTED_LENS));
