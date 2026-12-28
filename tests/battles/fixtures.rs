use pc_test_suite::prelude::*;

#[test]
fn ninth_species_bit_survives_send_out() -> Result<()> {
    let b = Battle::new(mon(SYLVEON, [MOONBLAST]), mon(MAGIKARP, [SPLASH]))?;
    assert_eq!(b.player().species, SYLVEON);
    Ok(())
}

#[test]
fn opponent_form_selects_regional_typing() -> Result<()> {
    let b = Battle::new(
        mon(MAGIKARP, [SPLASH]),
        mon(RAICHU, [THUNDERBOLT]).form(form::ALOLAN),
    )?;
    assert_eq!(b.opponent().types, [types::ELECTRIC, types::PSYCHIC]);
    Ok(())
}

#[test]
fn custom_level_reaches_the_active_battler() -> Result<()> {
    let b = Battle::new(mon(EEVEE, [SPLASH]).level(23), mon(MAGIKARP, [SPLASH]))?;
    assert_eq!(b.player().level, 23);
    Ok(())
}

#[test]
fn hp_is_read_as_a_big_endian_word() -> Result<()> {
    let b = Battle::new(
        mon(SNORLAX, [SPLASH]).level(100).hp(321),
        mon(MAGIKARP, [SPLASH]),
    )?;
    assert_eq!(b.player().hp, 321);
    Ok(())
}

#[test]
fn selects_hidden_ability() -> Result<()> {
    let b = Battle::new(
        mon(PIKACHU, [THUNDERBOLT]).ability(ability::LIGHTNING_ROD),
        mon(MAGIKARP, [SPLASH]),
    )?;
    assert_eq!(b.player().ability, ability::LIGHTNING_ROD);
    Ok(())
}

#[test]
fn move_pp_comes_from_the_rom() -> Result<()> {
    let b = Battle::new(mon(EEVEE, [TACKLE]), mon(MAGIKARP, [SPLASH]))?;
    assert_eq!(b.player().pp(TACKLE), 35);
    Ok(())
}

#[test]
fn custom_starting_pp_is_preserved() -> Result<()> {
    let b = Battle::new(
        mon(EEVEE, [SPLASH, GROWL]).pp(GROWL, 7),
        mon(MAGIKARP, [SPLASH]),
    )?;
    assert_eq!(b.player().pp(GROWL), 7);
    Ok(())
}

#[test]
fn adamant_boosts_physical_attack() -> Result<()> {
    let b = Battle::new(
        mon(EEVEE, [SPLASH]).nature(nature::ADAMANT),
        mon(EEVEE, [SPLASH]),
    )?;
    assert!(b.player().attack > b.opponent().attack);
    Ok(())
}

#[test]
fn speed_evs_change_move_order() -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [SPLASH]).evs([0, 0, 0, 252, 0, 0]),
        mon(EEVEE, [SPLASH]),
    )?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(t.first, Player);
    Ok(())
}

#[test]
fn attack_dv_changes_calculated_stat() -> Result<()> {
    let b = Battle::new(
        mon(EEVEE, [SPLASH]).dvs([15, 0, 15, 15, 15, 15]),
        mon(EEVEE, [SPLASH]),
    )?;
    assert!(b.player().attack < b.opponent().attack);
    Ok(())
}

#[test]
fn can_address_the_sixth_party_slot() -> Result<()> {
    let mut b = Battle::new(vec![mon(EEVEE, [SPLASH]); 6], mon(MAGIKARP, [SPLASH]))?;
    b.turn(switch(6), SPLASH)?;
    assert_eq!(b.player().slot, 6);
    Ok(())
}
