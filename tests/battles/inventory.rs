use pc_test_suite::prelude::*;

fn stocked() -> Result<Battle> {
    Battle::builder(
        [
            mon(MEW, [SPLASH, TACKLE]).hp(50).pp(TACKLE, 3),
            mon(EEVEE, [SPLASH]).hp(10),
        ],
        mon(SNORLAX, [SPLASH, DRAGON_RAGE]),
    )
    .bag([
        (item::POTION, 2),
        (item::X_ATTACK, 1),
        (item::POKE_BALL, 1),
        (item::ORAN_BERRY, 3),
        (item::ETHER, 1),
    ])
    .start()
}

#[test]
fn a_stack_in_each_pocket() -> Result<()> {
    let b = stocked()?;
    assert_eq!(b.quantity(item::POTION)?, 2);
    assert_eq!(b.quantity(item::X_ATTACK)?, 1);
    assert_eq!(b.quantity(item::POKE_BALL)?, 1);
    assert_eq!(b.quantity(item::ORAN_BERRY)?, 3);
    Ok(())
}

#[test]
fn an_empty_bag_has_no_potions() -> Result<()> {
    let b = Battle::new(mon(MEW, [SPLASH]), mon(SNORLAX, [SPLASH]))?;
    assert_eq!(b.quantity(item::POTION)?, 0);
    Ok(())
}

#[test]
fn the_player_can_use_a_potion() -> Result<()> {
    let mut b = stocked()?;
    b.turn(use_item(item::POTION), SPLASH)?;
    assert_eq!(b.player().hp, 70);
    assert_eq!(b.quantity(item::POTION)?, 1);
    Ok(())
}

#[test]
fn a_potion_can_restore_hp_on_the_bench() -> Result<()> {
    let mut b = stocked()?;
    b.turn(use_item(item::POTION).on(2), SPLASH)?;
    assert_eq!(b.party(Player, 2)?.hp, 30);
    assert_eq!(b.player().hp, 50);
    Ok(())
}

#[test]
fn a_berry_from_the_bag_restores_hp() -> Result<()> {
    let mut b = stocked()?;
    b.turn(use_item(item::ORAN_BERRY), SPLASH)?;
    assert_eq!(b.player().hp, 60);
    assert_eq!(b.quantity(item::ORAN_BERRY)?, 2);
    Ok(())
}

#[test]
fn the_last_use_removes_a_stack() -> Result<()> {
    let mut b = stocked()?;
    for _ in 0..2 {
        b.turn(use_item(item::POTION), SPLASH)?;
    }
    assert_eq!(b.quantity(item::POTION)?, 0);
    let e = b.check_action(Player, use_item(item::POTION)).unwrap_err();
    assert!(e.to_string().contains("no POTION"));
    Ok(())
}

#[test]
fn another_pocket_keeps_its_stack() -> Result<()> {
    let mut b = stocked()?;
    b.turn(use_item(item::X_ATTACK), SPLASH)?;
    assert_eq!(b.quantity(item::POTION)?, 2);
    Ok(())
}

#[test]
fn the_opponent_cannot_use_the_players_bag() -> Result<()> {
    let b = stocked()?;
    let e = b
        .check_action(Opponent, use_item(item::POTION))
        .unwrap_err();
    assert!(e.to_string().contains("only the player"));
    Ok(())
}

#[test]
fn the_player_can_select_a_valid_target() -> Result<()> {
    let b = stocked()?;
    b.check_action(Player, use_item(item::POTION).on(2))?;
    Ok(())
}

#[test]
fn a_missing_party_slot_is_invalid() -> Result<()> {
    let b = stocked()?;
    let e = b
        .check_action(Player, use_item(item::POTION).on(3))
        .unwrap_err();
    assert!(e.to_string().contains("outside"));
    Ok(())
}

#[test]
fn a_held_only_item_has_no_use_command() -> Result<()> {
    let b = crate::support::bag::stock(mon(MEW, [SPLASH]), item::LEFTOVERS)?;
    let e = b
        .check_action(Player, use_item(item::LEFTOVERS))
        .unwrap_err();
    assert!(e.to_string().contains("no Use command"));
    Ok(())
}

#[test]
fn an_item_takes_the_place_of_a_move() -> Result<()> {
    let mut b = stocked()?;
    let t = b.turn(use_item(item::POTION), SPLASH)?;
    assert_eq!(t.before.player.remaining_pp, t.after.player.remaining_pp);
    Ok(())
}

#[test]
fn the_opponent_still_has_an_action() -> Result<()> {
    let mut b = stocked()?;
    let t = b.turn(use_item(item::POTION), DRAGON_RAGE)?;
    assert_eq!(t.after_first.player.hp, 70);
    assert_eq!(t.after.player.hp, 30);
    Ok(())
}
