//! A new offer must use the current parties and the current choices.
use super::*;

fn one_quit(side: Side) -> Result<()> {
    let mut game = pair()?;
    let result = game.request_exit(side, 1)?;
    result.assert_synced();
    assert_eq!(
        result.view(side).exchanges,
        [TradeExchange {
            sent: TradeSignal::Quit,
            received: TradeSignal::Offer(1),
        }]
    );
    assert!(!result.completed());
    assert_eq!(game.party(Player, Player, 1)?.species, EEVEE);
    assert_eq!(game.party(Opponent, Player, 1)?.species, PIKACHU);
    game.finish()?.assert_synced();
    Ok(())
}

both_sides!(one_exit_request_cannot_close_the_room, one_quit());

#[test]
fn a_new_trade_can_follow_one_exit_request() -> Result<()> {
    let mut game = pair()?;
    game.request_exit(Player, 1)?;
    game.trade(1, 1)?;
    assert_eq!(game.saved(Player, 1)?.species, PIKACHU);
    Ok(())
}

#[test]
fn a_new_selection_replaces_a_canceled_offer() -> Result<()> {
    let mut game = LinkTrade::new(
        [mon(EEVEE, [TACKLE]), mon(MARILL, [SPLASH])],
        [mon(PIKACHU, [THUNDERBOLT]), mon(ABRA, [TELEPORT])],
    )?;
    game.offer(1, 1, Cancel, Accept)?;
    game.trade(2, 2)?.assert_synced();
    assert_eq!(game.saved(Player, 2)?.species, ABRA);
    assert_eq!(game.saved(Opponent, 2)?.species, MARILL);
    game.messages(Player).assert_has("Trade Marill for Abra?");
    game.messages(Player).assert_absent(CANCELED);
    assert!(game.transcript(Player).contains(CANCELED));
    Ok(())
}

#[test]
fn a_new_selection_can_follow_a_withdrawal() -> Result<()> {
    let mut game = LinkTrade::new(
        [mon(EEVEE, [TACKLE]), mon(MARILL, [SPLASH])],
        mon(PIKACHU, [THUNDERBOLT]),
    )?;
    game.withdraw(2, 1)?;
    game.offer(1, 1, Accept, Back)?.assert_synced();
    game.messages(Player).assert_has("Trade Eevee for Pikachu?");
    Ok(())
}

#[test]
fn a_second_trade_can_return_both_original_members() -> Result<()> {
    let mut game = pair()?;
    let a = game.party(Player, Player, 1)?;
    let b = game.party(Opponent, Player, 1)?;
    game.trade(1, 1)?;
    assert_eq!(game.party(Player, Player, 1)?, b);
    game.trade(1, 1)?.assert_synced();
    assert_eq!(game.saved(Player, 1)?, a);
    assert_eq!(game.saved(Opponent, 1)?, b);
    synced(&game)
}

#[test]
fn canceling_the_return_trip_keeps_the_first_save() -> Result<()> {
    let mut game = pair()?;
    game.trade(1, 1)?;
    game.offer(1, 1, Back, Accept)?;
    assert_eq!(game.saved(Player, 1)?.species, PIKACHU);
    assert_eq!(game.backup(Opponent, 1)?.species, EEVEE);
    game.messages(Player).assert_absent(COMPLETED);
    Ok(())
}

#[test]
fn the_next_offer_shows_the_evolved_species() -> Result<()> {
    let mut game = LinkTrade::new(
        mon(EEVEE, [TACKLE]),
        mon(ONIX, [TACKLE]).item(item::METAL_COAT),
    )?;
    game.trade(1, 1)?;
    game.offer(1, 1, Accept, Back)?;
    game.messages(Opponent)
        .assert_has("Trade Eevee for Steelix?");
    assert_eq!(game.party(Opponent, Opponent, 1)?.item, item::NO_ITEM);
    Ok(())
}

fn completion_byte(player: Species, opponent: Species, expected: u8) -> Result<()> {
    let mut game = LinkTrade::new(mon(player, [SPLASH]), mon(opponent, [SPLASH]))?;
    let result = game.trade(1, 1)?;
    result.assert_synced();
    let exchange = TradeExchange {
        sent: TradeSignal::Check(expected),
        received: TradeSignal::Check(expected),
    };
    assert_eq!(result.view(Player).exchanges[2..], [exchange]);
    Ok(())
}

#[test]
fn an_ordinary_trade_uses_zero() -> Result<()> {
    completion_byte(EEVEE, PIKACHU, 0)
}

#[test]
fn mew_on_the_clock_source_uses_one() -> Result<()> {
    completion_byte(MEW, PIKACHU, 1)
}

#[test]
fn mew_on_the_other_console_uses_one() -> Result<()> {
    completion_byte(EEVEE, MEW, 1)
}

#[test]
fn celebi_on_the_clock_source_uses_two() -> Result<()> {
    completion_byte(CELEBI, PIKACHU, 2)
}

#[test]
fn celebi_on_the_other_console_uses_two() -> Result<()> {
    completion_byte(EEVEE, CELEBI, 2)
}

#[test]
fn mew_takes_priority_over_celebi() -> Result<()> {
    completion_byte(MEW, CELEBI, 1)
}

#[test]
fn a_spiky_eared_pichu_keeps_its_form() -> Result<()> {
    let mut game = LinkTrade::new(
        mon(PICHU, [THUNDERSHOCK])
            .form(form::SPIKY_EARED)
            .female(true),
        mon(PICHU, [THUNDERSHOCK]).female(true),
    )?;
    game.trade(1, 1)?;
    assert_eq!(game.saved(Player, 1)?.form, form::PLAIN);
    assert_eq!(game.saved(Opponent, 1)?.form, form::SPIKY_EARED);
    Ok(())
}
