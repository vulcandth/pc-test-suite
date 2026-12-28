use item::{AMULET_COIN, MASTER_BALL, NO_ITEM};
use pc_test_suite::prelude::*;

fn user() -> Mon {
    mon(MEW, [PAY_DAY, TACKLE, DRAGON_RAGE, ROAR]).level(30)
}

fn foe() -> Mon {
    mon(SNORLAX, [SPLASH]).level(25).hp(38)
}

fn coins(lead: Item, bench: Item) -> Result<Battle> {
    let mut b = Battle::wild([user().item(lead), user().item(bench)], foe())?;
    b.roll_in(24, 23).turn(PAY_DAY, SPLASH)?;
    assert_eq!(b.pay_day_money()?, 150);
    Ok(b)
}

fn victory(lead: Item, bench: Item, change: bool) -> Result<(Battle, u32)> {
    let mut b = coins(lead, bench)?;
    let start = b.money()?;
    if change {
        b.turn(switch(2), SPLASH)?;
    }
    b.turn(DRAGON_RAGE, SPLASH)?;
    assert_eq!(b.state().outcome, Outcome::Won);
    b.finish()?;
    let gain = b.money()? - start;
    Ok((b, gain))
}

#[test]
fn a_wild_victory_pays_the_recorded_amount() -> Result<()> {
    let (_battle, amount) = victory(NO_ITEM, NO_ITEM, false)?;
    assert_eq!(amount, 150);
    Ok(())
}

#[test]
fn an_active_amulet_coin_doubles_the_amount() -> Result<()> {
    let (_battle, amount) = victory(AMULET_COIN, NO_ITEM, false)?;
    assert_eq!(amount, 300);
    Ok(())
}

#[test]
fn an_unused_amulet_coin_gives_no_bonus() -> Result<()> {
    let (_battle, amount) = victory(NO_ITEM, AMULET_COIN, false)?;
    assert_eq!(amount, 150);
    Ok(())
}

#[test]
fn sending_in_an_amulet_coin_after_pay_day_doubles_the_amount() -> Result<()> {
    let (_battle, amount) = victory(NO_ITEM, AMULET_COIN, true)?;
    assert_eq!(amount, 300);
    Ok(())
}

#[test]
fn withdrawing_an_amulet_coin_holder_keeps_the_bonus() -> Result<()> {
    let (_battle, amount) = victory(AMULET_COIN, NO_ITEM, true)?;
    assert_eq!(amount, 300);
    Ok(())
}

#[test]
fn a_second_amulet_coin_cannot_double_the_bonus_again() -> Result<()> {
    let (_battle, amount) = victory(AMULET_COIN, AMULET_COIN, true)?;
    assert_eq!(amount, 300);
    Ok(())
}

#[test]
fn the_message_shows_the_base_amount() -> Result<()> {
    let (b, _) = victory(NO_ITEM, NO_ITEM, false)?;
    b.messages().assert_contains("picked up ¥150!");
    Ok(())
}

#[test]
fn the_message_shows_the_amulet_coin_bonus() -> Result<()> {
    let (b, _) = victory(AMULET_COIN, NO_ITEM, false)?;
    b.messages().assert_contains("picked up ¥300!");
    Ok(())
}

fn leave(action: Action, outcome: Outcome, movement: Move) -> Result<()> {
    let mut b = Battle::builder(user(), foe())
        .wild()
        .bag([(MASTER_BALL, 1)])
        .start()?;
    let start = b.money()?;
    b.roll_in(24, 23).turn(movement, SPLASH)?;
    assert_eq!(
        b.pay_day_money()?,
        if movement == PAY_DAY { 150 } else { 0 }
    );
    b.turn(action, SPLASH)?;
    assert_eq!(b.state().outcome, outcome);
    b.finish()?;
    assert_eq!(b.money()?, start);
    Ok(())
}

#[test]
fn an_escape_gives_no_payment() -> Result<()> {
    leave(Run, Outcome::Escaped, PAY_DAY)
}

#[test]
fn roar_gives_no_payment() -> Result<()> {
    leave(ROAR.into(), Outcome::Fled, PAY_DAY)
}

#[test]
#[ignore = "The game pays Pay Day coins in this battle. See docs/regressions.md for version differences."]
fn a_capture_gives_no_payment() -> Result<()> {
    leave(use_item(MASTER_BALL).into(), Outcome::Caught, PAY_DAY)
}

#[test]
fn a_capture_after_tackle_gives_no_payment() -> Result<()> {
    leave(use_item(MASTER_BALL).into(), Outcome::Caught, TACKLE)
}

fn defeat(wild: bool) -> Result<()> {
    let enemy = mon(SNORLAX, [SPLASH, DRAGON_RAGE]).level(25);
    let setup = Battle::builder(user().hp(1), enemy);
    let mut b = if wild { setup.wild() } else { setup }.start()?;
    let start = b.money()?;
    b.turn(PAY_DAY, SPLASH)?;
    assert_eq!(b.pay_day_money()?, 150);
    if wild {
        b.turn(TACKLE, DRAGON_RAGE)?;
    } else {
        b.turn(Forfeit, SPLASH)?;
    }
    assert_eq!(b.state().outcome, Outcome::Lost);
    b.finish()?;
    assert!(b.money()? <= start);
    assert!(!b.messages().contains("picked up ¥"));
    Ok(())
}

#[test]
fn a_wild_defeat_gives_no_payment() -> Result<()> {
    defeat(true)
}

#[test]
fn a_forfeit_gives_no_payment() -> Result<()> {
    defeat(false)
}

fn opponent(choice: Move, expected: u32) -> Result<()> {
    let mut b = Battle::wild(mon(SNORLAX, [SPLASH, DRAGON_RAGE]), user().hp(38))?;
    let start = b.money()?;
    b.turn(SPLASH, choice)?;
    b.turn(DRAGON_RAGE, TACKLE)?;
    assert_eq!(b.state().outcome, Outcome::Won);
    b.finish()?;
    assert_eq!(b.money()? - start, expected);
    Ok(())
}

#[test]
fn the_player_collects_coins_from_a_wild_opponent() -> Result<()> {
    opponent(PAY_DAY, 150)
}

#[test]
fn a_wild_opponents_tackle_gives_no_coins() -> Result<()> {
    opponent(TACKLE, 0)
}

fn trainer(format: BattleFormat, item: Item, movement: Move) -> Result<(Battle, u32)> {
    let mut b = Battle::builder(user().item(item), foe().hp(1))
        .format(format)
        .start()?;
    let start = b.money()?;
    b.turn(movement, SPLASH)?;
    assert_eq!(b.state().outcome, Outcome::Won);
    b.finish()?;
    let gain = b.money()? - start;
    Ok((b, gain))
}

#[test]
fn a_trainer_knockout_adds_coins_to_the_prize() -> Result<()> {
    let (_base, prize) = trainer(BattleFormat::Standard, NO_ITEM, TACKLE)?;
    assert!(prize > 0);
    let (_battle, gain) = trainer(BattleFormat::Standard, NO_ITEM, PAY_DAY)?;
    assert_eq!(gain, prize + 150);
    Ok(())
}

#[test]
fn the_amulet_coin_doubles_both_coins_and_prize() -> Result<()> {
    let (_base, prize) = trainer(BattleFormat::Standard, NO_ITEM, TACKLE)?;
    let (_battle, gain) = trainer(BattleFormat::Standard, AMULET_COIN, PAY_DAY)?;
    assert_eq!(gain, 2 * (prize + 150));
    Ok(())
}

#[test]
#[ignore = "The game pays Pay Day coins in this battle. See docs/regressions.md for version differences."]
fn the_battle_tower_pays_no_coins_for_pay_day() -> Result<()> {
    let (_battle, gain) = trainer(BattleFormat::Tower, NO_ITEM, PAY_DAY)?;
    assert_eq!(gain, 0);
    Ok(())
}

#[test]
fn the_battle_tower_pays_no_prize_for_tackle() -> Result<()> {
    let (_battle, gain) = trainer(BattleFormat::Tower, NO_ITEM, TACKLE)?;
    assert_eq!(gain, 0);
    Ok(())
}
