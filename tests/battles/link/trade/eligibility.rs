//! A player must have at least one member that can battle after the exchange.
use super::*;

const CANNOT_BATTLE: &str = "If you trade that Pokémon, you won't be able to battle.";

fn refused(side: Side, incoming: Mon) -> Result<()> {
    let mut game = start_trade(
        side,
        mon(EEVEE, [SPLASH]),
        [mon(PIKACHU, [SPLASH]), incoming],
    )?;
    let (a, b) = if side == Player { (1, 2) } else { (2, 1) };
    let result = game.offer(a, b, Accept, Accept)?;
    result.assert_synced();
    assert!(result.view(side).refused);
    assert!(!result.view(side.other()).refused);
    game.messages(side).assert_has(CANNOT_BATTLE);
    game.messages(side.other()).assert_absent(CANNOT_BATTLE);
    for console in [Player, Opponent] {
        assert!(!result.view(console).saved);
        game.messages(console).assert_has(CANCELED);
        game.messages(console).assert_absent(COMPLETED);
    }
    assert_eq!(game.party(side, Player, 1)?.species, EEVEE);
    Ok(())
}

both_sides!(
    cannot_receive_a_fainted_member_for_the_last_fit_member,
    refused(mon(PICHU, [THUNDERSHOCK]).hp(0))
);
both_sides!(
    cannot_receive_an_egg_for_the_last_fit_member,
    refused(egg(PICHU, [THUNDERSHOCK]))
);

#[test]
fn one_hp_on_the_incoming_member_is_sufficient() -> Result<()> {
    let mut game = LinkTrade::new(
        mon(EEVEE, [SPLASH]),
        [mon(PIKACHU, [SPLASH]), mon(PICHU, [THUNDERSHOCK]).hp(1)],
    )?;
    game.trade(1, 2)?;
    assert_eq!(game.party(Player, Player, 1)?.hp, 1);
    game.messages(Player).assert_absent(CANNOT_BATTLE);
    Ok(())
}

#[test]
fn a_reserve_with_one_hp_permits_receipt_of_a_fainted_member() -> Result<()> {
    let mut game = LinkTrade::new(
        [mon(EEVEE, [SPLASH]), mon(ABRA, [SPLASH]).hp(1)],
        [mon(PIKACHU, [SPLASH]), mon(PICHU, [THUNDERSHOCK]).hp(0)],
    )?;
    game.trade(1, 2)?;
    assert!(game.party(Player, Player, 2)?.fainted());
    Ok(())
}

#[test]
fn a_fainted_reserve_does_not_make_the_trade_legal() -> Result<()> {
    let mut game = LinkTrade::new(
        [mon(EEVEE, [SPLASH]), mon(ABRA, [SPLASH]).hp(0)],
        [mon(PIKACHU, [SPLASH]), mon(PICHU, [THUNDERSHOCK]).hp(0)],
    )?;
    let result = game.offer(1, 2, Accept, Accept)?;
    assert!(result.view(Player).refused);
    game.messages(Player).assert_has(CANNOT_BATTLE);
    Ok(())
}

#[test]
fn an_egg_in_reserve_cannot_battle() -> Result<()> {
    let mut game = LinkTrade::new(
        [mon(EEVEE, [SPLASH]), egg(ABRA, [TELEPORT])],
        [mon(PIKACHU, [SPLASH]), mon(PICHU, [THUNDERSHOCK]).hp(0)],
    )?;
    let result = game.offer(1, 2, Accept, Accept)?;
    assert!(result.view(Player).refused);
    game.messages(Player).assert_has(CANNOT_BATTLE);
    Ok(())
}

#[test]
fn the_last_fit_member_can_be_in_slot_six() -> Result<()> {
    let mut team = vec![mon(ABRA, [TELEPORT]).hp(0); 5];
    team.push(mon(EEVEE, [TACKLE]));
    let mut game = LinkTrade::new(team, [mon(PIKACHU, [SPLASH]), egg(PICHU, [THUNDERSHOCK])])?;
    let result = game.offer(6, 2, Accept, Accept)?;
    assert!(result.view(Player).refused);
    assert_eq!(game.party(Player, Player, 6)?.species, EEVEE);
    Ok(())
}

#[test]
fn the_offer_menu_still_works_after_a_refusal() -> Result<()> {
    let mut game = LinkTrade::new(
        mon(EEVEE, [SPLASH]),
        [mon(PIKACHU, [SPLASH]), egg(PICHU, [THUNDERSHOCK])],
    )?;
    assert!(game.offer(1, 2, Accept, Accept)?.view(Player).refused);
    game.trade(1, 1)?;
    assert_eq!(game.saved(Player, 1)?.species, PIKACHU);
    game.messages(Player).assert_absent(CANNOT_BATTLE);
    Ok(())
}
