//! The sender removes the selected record. The receiver adds the new record at the end.
use super::*;

fn full() -> Result<LinkTrade> {
    LinkTrade::builder(
        [
            mon(EEVEE, [TACKLE]),
            mon(PIKACHU, [THUNDERBOLT]).nickname("Spark"),
            mon(SANDSHREW, [DIG]).form(form::ALOLAN),
            mon(MARILL, [SPLASH]),
            mon(ABRA, [TELEPORT]),
            mon(SYLVEON, [MOONBLAST])
                .item(item::LEFTOVERS)
                .dvs([15, 14, 15, 13, 15, 15]),
        ],
        [
            mon(BULBASAUR, [TACKLE]),
            mon(CHARMANDER, [EMBER]),
            mon(SQUIRTLE, [TACKLE]),
            mon(SANDSHREW, [DIG]),
            mon(SNORLAX, [SPLASH]),
            mon(CUBONE, [TACKLE])
                .nickname("Cubone-123")
                .dvs([15, 14, 15, 14, 15, 14]),
        ],
    )
    .trainer_ids(0xfeff, 0xfefe)
    .start()
}

#[test]
fn both_full_parties_reach_the_other_console() -> Result<()> {
    let game = full()?;
    assert!(!game.opening_bytes().is_empty());
    for side in [Player, Opponent] {
        assert_eq!(game.count(side, Player)?, 6);
    }
    synced(&game)
}

#[test]
fn a_shorter_party_does_not_gain_a_copy_of_the_other_reserves() -> Result<()> {
    let game = LinkTrade::new(
        mon(EEVEE, [SPLASH]),
        [mon(PIKACHU, [SPLASH]), mon(ABRA, [TELEPORT])],
    )?;
    assert_eq!(game.count(Player, Opponent)?, 2);
    assert_eq!(game.count(Opponent, Opponent)?, 1);
    assert!(game.party(Opponent, Opponent, 2).is_err());
    synced(&game)
}

#[test]
fn the_reserved_byte_in_both_trainer_ids_survives_transfer() -> Result<()> {
    let game = full()?;
    for (side, id) in [(Player, 0xfefe), (Opponent, 0xfeff)] {
        assert_eq!(game.emulator(side).word("wOTPlayerID")?, id);
        for slot in 1..=6 {
            assert_eq!(game.party(side, Opponent, slot)?.trainer_id, id);
        }
    }
    Ok(())
}

#[test]
fn the_last_records_restore_reserved_bytes_in_the_dvs() -> Result<()> {
    let game = full()?;
    assert_eq!(game.party(Player, Opponent, 6)?.dvs, [0xfe; 3]);
    assert_eq!(game.party(Opponent, Opponent, 6)?.dvs, [0xfe, 0xfd, 0xff]);
    Ok(())
}

#[test]
fn the_two_slots_can_be_different() -> Result<()> {
    let mut game = full()?;
    let result = game.offer(6, 2, Accept, Back)?;
    result.assert_synced();
    assert_eq!(
        result.view(Player).exchanges[0],
        TradeExchange {
            sent: TradeSignal::Offer(6),
            received: TradeSignal::Offer(2),
        }
    );
    game.messages(Player)
        .assert_has("Trade Sylveon for Charmander?");
    Ok(())
}

#[test]
fn removing_a_middle_member_preserves_the_order_of_the_survivors() -> Result<()> {
    let mut game = full()?;
    let before = (1..=6)
        .map(|n| game.party(Player, Player, n))
        .collect::<Result<Vec<_>>>()?;
    game.trade(2, 6)?;
    for (slot, old) in [1, 3, 4, 5, 6].into_iter().enumerate() {
        assert_eq!(game.party(Player, Player, slot as u8 + 1)?, before[old - 1]);
    }
    assert_eq!(game.party(Player, Player, 6)?.species, CUBONE);
    assert_eq!(game.count(Player, Player)?, 6);
    synced(&game)
}

#[test]
fn canceling_a_middle_offer_keeps_the_original_order() -> Result<()> {
    let mut game = full()?;
    let before = (1..=6)
        .map(|n| game.party(Player, Player, n))
        .collect::<Result<Vec<_>>>()?;
    game.offer(2, 6, Accept, Cancel)?;
    for (slot, member) in before.into_iter().enumerate() {
        assert_eq!(game.party(Player, Player, slot as u8 + 1)?, member);
    }
    synced(&game)
}

#[test]
fn slot_six_can_receive_an_extended_species_and_its_item() -> Result<()> {
    let mut game = full()?;
    let original = game.party(Player, Player, 6)?;
    game.trade(6, 6)?;
    let received = game.party(Opponent, Player, 6)?;
    assert_eq!(received.species, SYLVEON);
    assert_eq!(received.item, item::LEFTOVERS);
    assert_eq!(received, original);
    assert_eq!(game.saved(Opponent, 6)?, received);
    Ok(())
}

#[test]
fn regional_forms_remain_distinct_when_the_species_is_the_same() -> Result<()> {
    let mut game = full()?;
    game.trade(3, 4)?;
    assert_eq!(game.party(Player, Player, 6)?.form, form::PLAIN);
    assert_eq!(game.party(Opponent, Player, 6)?.form, form::ALOLAN);
    synced(&game)
}

#[test]
fn the_last_possible_nickname_character_survives_the_exchange() -> Result<()> {
    let mut game = full()?;
    game.trade(2, 6)?;
    assert_eq!(game.party(Player, Player, 6)?.nickname, "Cubone-123");
    assert_eq!(game.party(Opponent, Player, 6)?.nickname, "Spark");
    Ok(())
}

#[test]
fn the_prompt_uses_the_species_even_when_both_have_nicknames() -> Result<()> {
    let mut game = full()?;
    game.offer(2, 6, Accept, Back)?;
    game.messages(Player)
        .assert_has("Trade Pikachu for Cubone?");
    game.messages(Player).assert_absent("Spark");
    Ok(())
}

#[test]
fn the_first_member_can_go_to_the_end_of_a_shorter_party() -> Result<()> {
    let mut game = LinkTrade::new(
        [
            mon(EEVEE, [TACKLE]),
            mon(MARILL, [SPLASH]),
            mon(ABRA, [TELEPORT]),
        ],
        [mon(PIKACHU, [THUNDERBOLT]), mon(CUBONE, [TACKLE])],
    )?;
    game.trade(1, 1)?;
    assert_eq!(game.count(Player, Player)?, 3);
    assert_eq!(game.count(Opponent, Player)?, 2);
    assert_eq!(game.party(Player, Player, 3)?.species, PIKACHU);
    assert_eq!(game.party(Opponent, Player, 2)?.species, EEVEE);
    synced(&game)
}

#[test]
fn an_invalid_selection_leaves_the_next_offer_available() -> Result<()> {
    let mut game = pair()?;
    assert!(game.trade(0, 1).is_err());
    assert!(game.trade(1, 2).is_err());
    game.offer(1, 1, Accept, Back)?.assert_synced();
    game.messages(Player).assert_has(CANCELED);
    Ok(())
}
