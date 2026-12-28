mod leech_seed;
mod synchronize;

use pc_test_suite::prelude::*;

#[test]
fn opening_names_the_trainer_and_opponent() -> Result<()> {
    let b = Battle::new(mon(EEVEE, [GROWL]), mon(MAGIKARP, [SPLASH]))?;
    b.messages().assert_has("Youngster Joey sent out Magikarp!");
    Ok(())
}

#[test]
fn opening_does_not_include_a_move() -> Result<()> {
    let b = Battle::new(mon(EEVEE, [GROWL]), mon(MAGIKARP, [SPLASH]))?;
    b.messages().assert_absent("used Growl");
    Ok(())
}

#[test]
fn player_move_uses_the_player_name() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [GROWL]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(GROWL, SPLASH)?;
    b.messages().assert_has("Eevee used Growl!");
    Ok(())
}

#[test]
fn opponent_move_has_a_foe_prefix() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [GROWL]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(GROWL, SPLASH)?;
    b.messages().assert_has("Foe Magikarp used Splash!");
    Ok(())
}

#[test]
fn growl_names_the_affected_stat() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [GROWL]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(GROWL, SPLASH)?;
    b.messages().assert_has("Foe Magikarp's Attack fell!");
    Ok(())
}

#[test]
fn splash_does_not_report_an_attack_drop() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [SPLASH]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(SPLASH, SPLASH)?;
    b.messages().assert_absent("Attack fell");
    Ok(())
}

#[test]
fn two_splashes_give_two_identical_effect_messages() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [SPLASH]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(SPLASH, SPLASH)?;
    let count = b
        .messages()
        .as_slice()
        .iter()
        .filter(|s| *s == "But nothing happened.")
        .count();
    assert_eq!(count, 2);
    Ok(())
}

#[test]
fn faster_opponent_speaks_first() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [GROWL]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(GROWL, SPLASH)?;
    b.messages()
        .assert_order(&["Foe Magikarp used Splash!", "Eevee used Growl!"]);
    Ok(())
}

#[test]
fn priority_move_text_precedes_faster_opponent() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [QUICK_ATTACK]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(QUICK_ATTACK, SPLASH)?;
    b.messages()
        .assert_order(&["Eevee used Quick Attack!", "Foe Magikarp used Splash!"]);
    Ok(())
}

#[test]
fn turn_excludes_the_opening() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [GROWL]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(GROWL, SPLASH)?;
    b.messages().assert_absent("sent out");
    Ok(())
}

#[test]
fn next_turn_has_its_own_messages() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [GROWL, SPLASH]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(GROWL, SPLASH)?;
    b.turn(SPLASH, SPLASH)?;
    b.messages().assert_absent("Growl");
    Ok(())
}

#[test]
fn previous_turn_keeps_its_messages() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [GROWL, SPLASH]), mon(MAGIKARP, [SPLASH]))?;
    let first = b.turn(GROWL, SPLASH)?;
    b.turn(SPLASH, SPLASH)?;
    first.messages.assert_has("Eevee used Growl!");
    Ok(())
}

#[test]
fn miss_names_the_user() -> Result<()> {
    let mut b = Battle::new(mon(PIKACHU, [THUNDER_WAVE]), mon(EEVEE, [SPLASH]))?;
    b.rolls([90]).turn(THUNDER_WAVE, SPLASH)?;
    b.messages().assert_has("Pikachu's attack missed!");
    Ok(())
}

#[test]
fn hit_omits_the_miss_message() -> Result<()> {
    let mut b = Battle::new(mon(PIKACHU, [THUNDER_WAVE]), mon(EEVEE, [SPLASH]))?;
    b.rolls([89]).turn(THUNDER_WAVE, SPLASH)?;
    b.messages().assert_absent("attack missed");
    Ok(())
}

#[test]
fn paralysis_text_includes_the_scrolled_line() -> Result<()> {
    let mut b = Battle::new(mon(PIKACHU, [THUNDER_WAVE]), mon(EEVEE, [SPLASH]))?;
    b.rolls([89]).turn(THUNDER_WAVE, SPLASH)?;
    b.messages()
        .assert_has("Foe Eevee is paralyzed! It might not attack!");
    Ok(())
}

#[test]
fn miss_omits_paralysis_text() -> Result<()> {
    let mut b = Battle::new(mon(PIKACHU, [THUNDER_WAVE]), mon(EEVEE, [SPLASH]))?;
    b.rolls([90]).turn(THUNDER_WAVE, SPLASH)?;
    b.messages().assert_absent("paralyzed");
    Ok(())
}

#[test]
fn full_paralysis_prevents_the_move_announcement() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [GROWL]).status(Status::Paralysis),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.rolls([63]).turn(GROWL, SPLASH)?;
    b.messages().assert_absent("used Growl");
    Ok(())
}

#[test]
fn a_paralyzed_user_can_announce_a_move() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [GROWL]).status(Status::Paralysis),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.rolls([64]).turn(GROWL, SPLASH)?;
    b.messages().assert_has("Eevee used Growl!");
    Ok(())
}

#[test]
fn poison_text_follows_both_actions() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).status(Status::Poison),
        mon(MAGIKARP, [SPLASH]),
    )?;
    b.turn(SPLASH, SPLASH)?;
    b.messages()
        .assert_order(&["Foe Magikarp used", "Eevee used", "hurt by poison!"]);
    Ok(())
}

#[test]
fn healthy_player_has_no_poison_message() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [SPLASH]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(SPLASH, SPLASH)?;
    b.messages().assert_absent("hurt by poison");
    Ok(())
}

#[test]
fn immunity_names_the_ghost() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [TACKLE]), mon(GASTLY, [SPLASH]))?;
    b.turn(TACKLE, SPLASH)?;
    b.messages().assert_has("It doesn't affect Foe Gastly!");
    Ok(())
}

#[test]
fn neutral_hit_has_no_immunity_message() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [TACKLE]), mon(EEVEE, [SPLASH]))?;
    b.turn(TACKLE, SPLASH)?;
    b.messages().assert_absent("doesn't affect");
    Ok(())
}

#[test]
fn weakness_has_a_super_effective_message() -> Result<()> {
    let mut b = Battle::new(mon(SQUIRTLE, [WATER_GUN]), mon(CHARMANDER, [SPLASH]))?;
    b.turn(WATER_GUN, SPLASH)?;
    b.messages().assert_has("It's super effective!");
    Ok(())
}

#[test]
fn neutral_hit_has_no_effectiveness_message() -> Result<()> {
    let mut b = Battle::new(mon(SQUIRTLE, [WATER_GUN]), mon(EEVEE, [SPLASH]))?;
    b.turn(WATER_GUN, SPLASH)?;
    b.messages().assert_absent("effective");
    Ok(())
}

#[test]
fn resistance_has_a_not_very_effective_message() -> Result<()> {
    let mut b = Battle::new(mon(SQUIRTLE, [WATER_GUN]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(WATER_GUN, SPLASH)?;
    b.messages().assert_has("It's not very effective…");
    Ok(())
}

#[test]
fn double_weakness_has_a_distinct_message() -> Result<()> {
    let mut b = Battle::new(mon(SQUIRTLE, [WATER_GUN]), mon(GEODUDE, [SPLASH]))?;
    b.turn(WATER_GUN, SPLASH)?;
    b.messages().assert_has("It's extremely effective!");
    Ok(())
}

#[test]
fn double_resistance_has_a_distinct_message() -> Result<()> {
    let mut b = Battle::new(mon(SQUIRTLE, [WATER_GUN]), mon(KINGDRA, [SPLASH]))?;
    b.turn(WATER_GUN, SPLASH)?;
    b.messages().assert_has("It's mostly ineffective…");
    Ok(())
}

#[test]
fn knockout_names_the_fainted_opponent() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [TACKLE]), mon(MAGIKARP, [SPLASH]).hp(1))?;
    b.turn(TACKLE, SPLASH)?;
    b.messages().assert_has("The foe Magikarp fainted!");
    Ok(())
}

#[test]
fn surviving_opponent_has_no_faint_message() -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [TACKLE]), mon(MAGIKARP, [SPLASH]))?;
    b.turn(TACKLE, SPLASH)?;
    b.messages().assert_absent("fainted");
    Ok(())
}
