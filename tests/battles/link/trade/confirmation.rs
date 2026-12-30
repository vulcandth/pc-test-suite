//! Each player can cancel. One acceptance cannot complete a trade.
use super::*;

fn cancel(side: Side, decision: TradeDecision) -> Result<()> {
    let mut game = pair()?;
    let original = [
        game.party(Player, Player, 1)?,
        game.party(Opponent, Player, 1)?,
    ];
    let (a, b) = if side == Player {
        (decision, Accept)
    } else {
        (Accept, decision)
    };
    let result = game.offer(1, 1, a, b)?;
    result.assert_synced();
    assert_eq!(
        result.view(side).exchanges[1],
        TradeExchange {
            sent: TradeSignal::Cancel,
            received: TradeSignal::Accept,
        }
    );
    for (console, member) in [Player, Opponent].into_iter().zip(original) {
        assert!(!result.view(console).saved);
        assert_eq!(game.party(console, Player, 1)?, member);
        assert_eq!(game.saved(console, 1)?, member);
    }
    Ok(())
}

both_sides!(the_cancel_row_stops_the_trade, cancel(Cancel));
both_sides!(the_b_button_stops_the_trade, cancel(Back));

#[test]
fn two_acceptances_exchange_the_members() -> Result<()> {
    let mut game = pair()?;
    let result = game.trade(1, 1)?;
    result.assert_synced();
    assert_eq!(
        result.view(Player).exchanges[1],
        TradeExchange {
            sent: TradeSignal::Accept,
            received: TradeSignal::Accept,
        }
    );
    assert_eq!(game.party(Player, Player, 1)?.species, PIKACHU);
    assert_eq!(game.party(Opponent, Player, 1)?.species, EEVEE);
    Ok(())
}

#[test]
fn two_cancellations_return_to_selection() -> Result<()> {
    let mut game = pair()?;
    let result = game.offer(1, 1, Cancel, Back)?;
    result.assert_synced();
    assert_eq!(
        result.view(Opponent).exchanges[1],
        TradeExchange {
            sent: TradeSignal::Cancel,
            received: TradeSignal::Cancel,
        }
    );
    assert!(!result.completed());
    game.finish()?;
    Ok(())
}

#[test]
fn withdrawing_before_the_offer_sends_no_slot() -> Result<()> {
    let mut game = pair()?;
    let result = game.withdraw(1, 1)?;
    assert!(result.bytes.is_empty());
    for side in [Player, Opponent] {
        assert!(result.view(side).exchanges.is_empty());
        game.messages(side).assert_absent("Trade ");
        game.messages(side).assert_absent(CANCELED);
    }
    Ok(())
}

#[test]
fn leaving_the_room_exchanges_quit_signals() -> Result<()> {
    let mut game = pair()?;
    let result = game.finish()?;
    result.assert_synced();
    assert_eq!(
        result.view(Player).exchanges,
        [TradeExchange {
            sent: TradeSignal::Quit,
            received: TradeSignal::Quit,
        }]
    );
    assert!(!result.completed());
    assert!(game.trade(1, 1).is_err());
    Ok(())
}

#[test]
fn each_prompt_names_the_local_species_first() -> Result<()> {
    let mut game = pair()?;
    game.offer(1, 1, Accept, Cancel)?;
    game.messages(Player).assert_has("Trade Eevee for Pikachu?");
    game.messages(Opponent)
        .assert_has("Trade Pikachu for Eevee?");
    Ok(())
}

#[test]
fn both_games_show_the_cancellation_instead_of_completion() -> Result<()> {
    let mut game = pair()?;
    game.offer(1, 1, Accept, Cancel)?;
    for side in [Player, Opponent] {
        game.messages(side).assert_has(CANCELED);
        game.messages(side).assert_absent(COMPLETED);
    }
    Ok(())
}

#[test]
fn both_games_show_completion_after_the_handoff() -> Result<()> {
    let mut game = pair()?;
    game.trade(1, 1)?;
    for (side, name) in [(Player, "Pikachu"), (Opponent, "Eevee")] {
        let text = game.messages(side);
        text.assert_order(&["Trade ", &format!("Take good care of {name}."), COMPLETED]);
        text.assert_absent(CANCELED);
    }
    Ok(())
}
