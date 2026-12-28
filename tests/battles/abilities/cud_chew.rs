use pc_test_suite::{Item, prelude::*};

fn berry(ability: Ability, item: Item, hp: u16) -> Result<Battle> {
    let mut b = Battle::new(
        mon(FARIGIRAF, [SPLASH]).ability(ability).hp(hp).item(item),
        mon(EEVEE, [DRAGON_RAGE, SPLASH]),
    )?;
    b.turn(SPLASH, DRAGON_RAGE)?;
    assert_eq!(b.player().item, item::NO_ITEM);
    Ok(b)
}

#[test]
fn first_use_restores_ten_hp() -> Result<()> {
    let b = berry(ability::CUD_CHEW, item::ORAN_BERRY, 110)?;
    assert_eq!(b.player().hp, 80);
    Ok(())
}

#[test]
fn no_ability_message_on_the_first_turn() -> Result<()> {
    let b = berry(ability::CUD_CHEW, item::ORAN_BERRY, 110)?;
    b.messages().assert_absent("Cud Chew");
    Ok(())
}

#[test]
fn announces_reuse_on_the_next_turn() -> Result<()> {
    let mut b = berry(ability::CUD_CHEW, item::ORAN_BERRY, 110)?;
    b.turn(SPLASH, SPLASH)?;
    b.messages().assert_has("Farigiraf's Cud Chew");
    Ok(())
}

#[test]
#[ignore = "The second Oran Berry restores the current HP instead of 10 HP"]
fn restores_ten_more_hp_on_the_next_turn() -> Result<()> {
    let mut b = berry(ability::CUD_CHEW, item::ORAN_BERRY, 110)?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().hp, 90);
    Ok(())
}

#[test]
#[ignore = "The second Oran Berry restores the current HP instead of 10 HP"]
fn the_second_oran_heal_is_independent_of_hp() -> Result<()> {
    let mut b = berry(ability::CUD_CHEW, item::ORAN_BERRY, 80)?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().hp, 60);
    Ok(())
}

#[test]
fn berry_works_once_without_cud_chew() -> Result<()> {
    let mut b = berry(ability::SAP_SIPPER, item::ORAN_BERRY, 110)?;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().hp, 80);
    Ok(())
}

#[test]
fn sitrus_restores_a_quarter_again() -> Result<()> {
    let mut b = berry(ability::CUD_CHEW, item::SITRUS_BERRY, 80)?;
    let hp = b.player().hp;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().hp - hp, b.player().max_hp / 4);
    Ok(())
}

#[test]
fn sitrus_does_not_repeat_without_cud_chew() -> Result<()> {
    let mut b = berry(ability::SAP_SIPPER, item::SITRUS_BERRY, 80)?;
    let hp = b.player().hp;
    b.turn(SPLASH, SPLASH)?;
    assert_eq!(b.player().hp, hp);
    Ok(())
}
