use super::*;
use crate::support::capture::wild;

fn target() -> Mon {
    mon(EEVEE, [SPLASH])
}
fn registration(target: Mon, rolls: &[u8]) -> Result<Battle> {
    let mut b = Battle::builder(lead(), target)
        .wild()
        .bag([(item::POKE_BALL, 1)])
        .start()?;
    b.shake_rolls(rolls.iter().copied())
        .turn(use_item(item::POKE_BALL), SPLASH)?;
    Ok(b)
}
#[test]
fn the_wild_target_counts_as_seen() -> Result<()> {
    let b = wild().start()?;
    assert!(b.pokedex(EEVEE)?.seen);
    Ok(())
}

#[test]
fn a_different_species_stays_unseen() -> Result<()> {
    let b = wild().start()?;
    assert!(!b.pokedex(GROWLITHE)?.seen);
    Ok(())
}

#[test]
fn the_first_encounter_does_not_count_as_a_catch() -> Result<()> {
    let b = wild().start()?;
    assert!(!b.pokedex(EEVEE)?.caught);
    Ok(())
}

#[test]
fn the_previous_catch_is_available_on_entry() -> Result<()> {
    let b = wild().caught_before().start()?;
    assert!(b.pokedex(EEVEE)?.caught);
    Ok(())
}

#[test]
fn a_catch_sets_the_flag() -> Result<()> {
    let b = registration(target(), &[0; 4])?;
    assert!(b.pokedex(EEVEE)?.caught);
    Ok(())
}

#[test]
fn the_last_bad_shake_leaves_the_flag_clear() -> Result<()> {
    let b = registration(target(), &[0, 0, 0, 255])?;
    assert!(!b.pokedex(EEVEE)?.caught);
    Ok(())
}

#[test]
fn a_failed_attempt_does_not_erase_an_earlier_catch() -> Result<()> {
    let mut b = wild().caught_before().bag([(item::POKE_BALL, 1)]).start()?;
    b.shake_rolls([255])
        .turn(use_item(item::POKE_BALL), SPLASH)?;
    assert!(b.pokedex(EEVEE)?.caught);
    Ok(())
}

#[test]
fn escape_does_not_set_the_flag() -> Result<()> {
    let mut b = wild().start()?;
    b.turn(Run, SPLASH)?;
    assert_eq!(b.state().outcome, Outcome::Escaped);
    assert!(!b.pokedex(EEVEE)?.caught);
    Ok(())
}

#[test]
fn a_catch_stays_registered_after_exit() -> Result<()> {
    let mut b = registration(target(), &[0; 4])?;
    b.finish()?;
    assert!(b.pokedex(EEVEE)?.caught);
    Ok(())
}

#[test]
fn the_player_can_register_a_different_species() -> Result<()> {
    let b = wild().caught_species([VULPIX]).start()?;
    assert_eq!(
        b.pokedex(VULPIX)?,
        Registration {
            seen: true,
            caught: true
        }
    );
    Ok(())
}

#[test]
fn a_different_species_does_not_register_the_target() -> Result<()> {
    let b = wild().caught_species([VULPIX]).start()?;
    assert!(!b.pokedex(EEVEE)?.caught);
    Ok(())
}

#[test]
fn a_duplicate_entry_counts_once() -> Result<()> {
    let mut b = wild()
        .caught_species([VULPIX, VULPIX])
        .bag([(item::POKE_BALL, 1)])
        .start()?;
    let t = b.turn(use_item(item::POKE_BALL), SPLASH)?;
    assert_eq!(t.capture.expect("throw").owned, 1);
    Ok(())
}

#[test]
fn two_species_count_twice() -> Result<()> {
    let mut b = wild()
        .caught_species([VULPIX, PIKACHU])
        .bag([(item::POKE_BALL, 1)])
        .start()?;
    let t = b.turn(use_item(item::POKE_BALL), SPLASH)?;
    assert_eq!(t.capture.expect("throw").owned, 2);
    Ok(())
}

#[test]
fn the_ninth_species_bit_selects_togekiss() -> Result<()> {
    let b = registration(mon(TOGEKISS, [SPLASH]), &[0; 4])?;
    assert!(b.pokedex(TOGEKISS)?.caught);
    Ok(())
}

#[test]
fn togekiss_does_not_register_its_low_byte() -> Result<()> {
    let b = registration(mon(TOGEKISS, [SPLASH]), &[0; 4])?;
    let low = Species::from_id(TOGEKISS.id() & 0xff).expect("low byte species");
    assert!(!b.pokedex(low)?.caught);
    Ok(())
}

#[test]
fn a_regional_catch_registers_its_form() -> Result<()> {
    let b = registration(mon(VULPIX, [SPLASH]).form(form::ALOLAN), &[0; 4])?;
    assert!(b.pokedex_form(VULPIX, form::ALOLAN)?.caught);
    Ok(())
}

#[test]
fn a_plain_catch_leaves_the_regional_form_open() -> Result<()> {
    let b = registration(mon(VULPIX, [SPLASH]), &[0; 4])?;
    assert!(!b.pokedex_form(VULPIX, form::ALOLAN)?.caught);
    Ok(())
}

#[test]
fn a_regional_catch_leaves_the_plain_form_open() -> Result<()> {
    let b = registration(mon(VULPIX, [SPLASH]).form(form::ALOLAN), &[0; 4])?;
    assert!(!b.pokedex(VULPIX)?.caught);
    Ok(())
}

#[test]
fn a_plain_catch_registers_the_plain_form() -> Result<()> {
    let b = registration(mon(VULPIX, [SPLASH]), &[0; 4])?;
    assert!(b.pokedex(VULPIX)?.caught);
    Ok(())
}

#[test]
fn a_standard_opponent_counts_as_seen() -> Result<()> {
    let b = Battle::new(lead(), target())?;
    assert!(b.pokedex(EEVEE)?.seen);
    Ok(())
}

#[test]
fn a_tower_opponent_does_not_count_as_seen() -> Result<()> {
    let b = Battle::builder(lead(), target())
        .format(BattleFormat::Tower)
        .start()?;
    assert!(!b.pokedex(EEVEE)?.seen);
    Ok(())
}

#[test]
fn an_egg_has_no_entry() -> Result<()> {
    let b = wild().start()?;
    assert!(b.pokedex(EGG).is_err());
    Ok(())
}

#[test]
fn a_zero_form_is_invalid() -> Result<()> {
    let b = wild().start()?;
    assert!(b.pokedex_form(EEVEE, 0).is_err());
    Ok(())
}
