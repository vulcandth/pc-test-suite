//! Check one part of a received record or a saved copy.
use super::*;

fn detailed() -> Result<LinkTrade> {
    LinkTrade::new(
        mon(PIKACHU, [THUNDERBOLT, QUICK_ATTACK, SPLASH, TACKLE])
            .level(37)
            .xp_to_next(5)
            .item(item::LEFTOVERS)
            .status(Status::Paralysis)
            .hp(7)
            .pp_ups(THUNDERBOLT, 2)
            .pp(THUNDERBOLT, 1)
            .pp(SPLASH, 0)
            .pp_ups(TACKLE, 3)
            .evs([1, 10, 20, 30, 40, 50])
            .dvs([15, 14, 13, 12, 11, 10])
            .female(true)
            .nature(nature::MODEST)
            .happiness(222),
        mon(EEVEE, [TACKLE]).happiness(1),
    )
}

#[test]
fn current_hp_and_status_travel_with_the_member() -> Result<()> {
    let mut game = detailed()?;
    game.trade(1, 1)?;
    let received = game.party(Opponent, Player, 1)?;
    assert_eq!((received.hp, received.status), (7, Status::Paralysis));
    let other = game.party(Player, Player, 1)?;
    assert_eq!((other.hp, other.status), (other.max_hp, Status::Healthy));
    Ok(())
}

#[test]
fn move_order_pp_and_pp_ups_travel_together() -> Result<()> {
    let mut game = detailed()?;
    let before = game.party(Player, Player, 1)?;
    game.trade(1, 1)?;
    let after = game.party(Opponent, Player, 1)?;
    assert_eq!(after.moves, before.moves);
    assert_eq!(after.remaining_pp, before.remaining_pp);
    assert_eq!(after.pp_up_counts, [2, 0, 0, 3]);
    assert_eq!(after.pp(SPLASH), 0);
    Ok(())
}

#[test]
fn a_trade_preserves_experience_and_stat_inputs() -> Result<()> {
    let mut game = detailed()?;
    let before = game.party(Player, Player, 1)?;
    game.trade(1, 1)?;
    let after = game.party(Opponent, Player, 1)?;
    assert_eq!(after.level, 37);
    assert_eq!(after.experience, before.experience);
    assert_eq!(after.evs, before.evs);
    assert_eq!(after.dvs, before.dvs);
    assert_eq!(after.personality, before.personality);
    Ok(())
}

#[test]
fn the_original_trainer_stays_on_the_member() -> Result<()> {
    let mut game = pair()?;
    game.trade(1, 1)?;
    for (side, trainer, id) in [(Player, "PB", 0x5678), (Opponent, "PA", 0x1234)] {
        let received = game.party(side, Player, 1)?;
        assert_eq!(received.trainer, trainer);
        assert_eq!(received.trainer_id, id);
        assert_ne!(game.emulator(side).word("wPlayerID")?, id);
    }
    Ok(())
}

#[test]
fn a_trade_resets_high_and_low_friendship_to_seventy() -> Result<()> {
    let mut game = detailed()?;
    game.trade(1, 1)?;
    assert_eq!(game.party(Player, Player, 1)?.happiness, 70);
    assert_eq!(game.party(Opponent, Player, 1)?.happiness, 70);
    Ok(())
}

#[test]
fn a_canceled_offer_keeps_each_friendship_value() -> Result<()> {
    let mut game = detailed()?;
    game.offer(1, 1, Accept, Cancel)?;
    assert_eq!(game.party(Player, Player, 1)?.happiness, 222);
    assert_eq!(game.party(Opponent, Player, 1)?.happiness, 1);
    Ok(())
}

#[test]
fn both_save_copies_contain_the_received_member() -> Result<()> {
    let mut game = detailed()?;
    game.trade(1, 1)?;
    game.finish()?;
    for (side, species) in [(Player, EEVEE), (Opponent, PIKACHU)] {
        let member = game.party(side, Player, 1)?;
        assert_eq!(member.species, species);
        assert_eq!(game.saved(side, 1)?, member);
        assert_eq!(game.backup(side, 1)?, member);
    }
    Ok(())
}

#[test]
fn a_trade_registers_the_received_species() -> Result<()> {
    let mut game = pair()?;
    assert_eq!(
        game.registration(Player, PIKACHU, form::PLAIN)?,
        Registration::default()
    );
    game.trade(1, 1)?;
    assert_eq!(
        game.registration(Player, PIKACHU, form::PLAIN)?,
        Registration {
            seen: true,
            caught: true
        }
    );
    Ok(())
}

#[test]
fn seeing_the_other_offer_does_not_register_it() -> Result<()> {
    let mut game = pair()?;
    game.offer(1, 1, Accept, Back)?;
    assert_eq!(
        game.registration(Player, PIKACHU, form::PLAIN)?,
        Registration::default()
    );
    Ok(())
}

fn with_egg() -> Result<LinkTrade> {
    LinkTrade::new(
        [mon(PIKACHU, [SPLASH]), egg(PICHU, [THUNDERSHOCK])],
        [mon(EEVEE, [SPLASH]), mon(ABRA, [TELEPORT])],
    )
}

#[test]
fn a_received_egg_keeps_its_hatch_cycles() -> Result<()> {
    let mut game = with_egg()?;
    let before = game.party(Player, Player, 2)?;
    assert_ne!(before.happiness, 70);
    game.trade(2, 2)?;
    let after = game.saved(Opponent, 2)?;
    assert!(after.is_egg);
    assert_eq!(after.species, PICHU);
    assert_eq!(after.happiness, before.happiness);
    assert_eq!(after.hp, 0);
    Ok(())
}

#[test]
fn an_egg_does_not_register_the_species_inside() -> Result<()> {
    let mut game = with_egg()?;
    game.trade(2, 2)?;
    assert_eq!(
        game.registration(Opponent, PICHU, form::PLAIN)?,
        Registration::default()
    );
    Ok(())
}

#[test]
fn the_offer_identifies_an_egg_without_naming_its_species() -> Result<()> {
    let mut game = with_egg()?;
    game.offer(2, 2, Accept, Back)?;
    game.messages(Opponent).assert_has("Trade Abra for Egg?");
    game.messages(Opponent).assert_absent("Pichu");
    Ok(())
}

#[test]
fn a_trade_evolution_updates_a_species_name() -> Result<()> {
    let mut game = LinkTrade::new(mon(EEVEE, [SPLASH]), mon(HAUNTER, [LICK]))?;
    game.trade(1, 1)?;
    assert_eq!(game.saved(Player, 1)?.nickname, "Gengar");
    Ok(())
}

#[test]
fn a_trade_evolution_keeps_a_custom_nickname() -> Result<()> {
    let mut game = LinkTrade::new(mon(EEVEE, [SPLASH]), mon(HAUNTER, [LICK]).nickname("Shade"))?;
    game.trade(1, 1)?;
    let received = game.saved(Player, 1)?;
    assert_eq!(received.species, GENGAR);
    assert_eq!(received.nickname, "Shade");
    Ok(())
}
