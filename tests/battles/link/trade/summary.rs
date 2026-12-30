//! Reading a summary must leave the trade connection open.
use super::*;

fn parties() -> Result<LinkTrade> {
    LinkTrade::new(
        [
            mon(EEVEE, [TACKLE]),
            mon(SANDSHREW, [DIG]).form(form::ALOLAN),
        ],
        [mon(PIKACHU, [THUNDERBOLT]), mon(SYLVEON, [MOONBLAST])],
    )
}

fn inspect(side: Side, team: Side) -> Result<()> {
    let mut game = parties()?;
    let expected = game.party(side, team, 2)?.member;
    let summary = game.summary(side, team, 2)?;
    assert_eq!(summary, expected);
    Ok(())
}

both_sides!(local_summary_uses_the_selected_reserve, inspect(Player));
both_sides!(partner_summary_uses_the_received_reserve, inspect(Opponent));

#[test]
fn a_summary_does_not_offer_either_member() -> Result<()> {
    let mut game = parties()?;
    game.summary(Player, Opponent, 1)?;
    assert!(game.messages(Player).as_slice().is_empty());
    assert_eq!(game.party(Player, Player, 1)?.species, EEVEE);
    assert_eq!(game.party(Opponent, Player, 1)?.species, PIKACHU);
    game.finish()?.assert_synced();
    Ok(())
}

#[test]
fn an_offer_after_a_summary_uses_the_new_selection() -> Result<()> {
    let mut game = parties()?;
    game.summary(Player, Player, 2)?;
    game.offer(1, 1, Accept, Back)?.assert_synced();
    game.messages(Player).assert_has("Trade Eevee for Pikachu?");
    Ok(())
}

#[test]
fn the_summary_can_display_an_egg() -> Result<()> {
    let mut game = LinkTrade::new(
        [mon(EEVEE, [TACKLE]), mon(ABRA, [TELEPORT])],
        [mon(PIKACHU, [THUNDERBOLT]), egg(PICHU, [THUNDERSHOCK])],
    )?;
    assert!(game.summary(Player, Opponent, 2)?.is_egg);
    Ok(())
}

fn unequal(side: Side, slot: u8) -> Result<()> {
    let mut game = start_trade(
        side,
        mon(EEVEE, [TACKLE]),
        [mon(PIKACHU, [THUNDERBOLT]), mon(ABRA, [TELEPORT])],
    )?;
    let selected = game.party(side, Opponent, slot)?;
    let summary = game.summary(side, Opponent, slot)?;
    assert_eq!(summary, selected.member);
    Ok(())
}

both_sides!(
    the_first_partner_slot_opens_with_a_shorter_local_party,
    unequal(1)
);
both_sides!(
    the_second_partner_slot_opens_with_a_shorter_local_party,
    unequal(2),
    ignore_both = "Trade summary checks the local count. See docs/regressions.md."
);

#[test]
#[ignore = "Trade summary checks the local count. See docs/regressions.md."]
fn a_partner_egg_beyond_the_local_party_can_open() -> Result<()> {
    let mut game = LinkTrade::new(
        mon(EEVEE, [TACKLE]),
        [mon(PIKACHU, [THUNDERBOLT]), egg(PICHU, [THUNDERSHOCK])],
    )?;
    assert!(game.summary(Player, Opponent, 2)?.is_egg);
    Ok(())
}

#[test]
#[ignore = "Trade summary checks the local count. See docs/regressions.md."]
fn the_second_partner_summary_replaces_the_previous_member() -> Result<()> {
    let mut game = LinkTrade::new(
        mon(EEVEE, [TACKLE]),
        [mon(PIKACHU, [THUNDERBOLT]), mon(ABRA, [TELEPORT])],
    )?;
    assert_eq!(game.summary(Player, Opponent, 1)?.species, PIKACHU);
    assert_eq!(game.summary(Player, Opponent, 2)?.species, ABRA);
    Ok(())
}

#[test]
fn down_opens_the_next_partner_summary_with_equal_party_sizes() -> Result<()> {
    let mut game = parties()?;
    assert_eq!(game.next_summary(Player, Opponent, 1)?.species, SYLVEON);
    Ok(())
}

#[test]
fn down_stops_at_the_partners_last_slot_with_equal_party_sizes() -> Result<()> {
    let mut game = parties()?;
    assert_eq!(game.next_summary(Player, Opponent, 2)?.species, SYLVEON);
    Ok(())
}

#[test]
fn down_uses_the_local_count_for_a_local_summary() -> Result<()> {
    let mut game = LinkTrade::new(
        [mon(PIKACHU, [THUNDERBOLT]), mon(ABRA, [TELEPORT])],
        mon(EEVEE, [TACKLE]),
    )?;
    assert_eq!(game.next_summary(Player, Player, 1)?.species, ABRA);
    Ok(())
}

#[test]
#[ignore = "Trade summary checks the local count. See docs/regressions.md."]
fn down_can_reach_a_partner_slot_above_the_local_count() -> Result<()> {
    let mut game = LinkTrade::new(
        mon(EEVEE, [TACKLE]),
        [mon(PIKACHU, [THUNDERBOLT]), mon(ABRA, [TELEPORT])],
    )?;
    assert_eq!(game.next_summary(Player, Opponent, 1)?.species, ABRA);
    Ok(())
}

#[test]
#[ignore = "Trade summary checks the local count. See docs/regressions.md."]
fn down_cannot_pass_the_last_slot_of_a_shorter_partner_party() -> Result<()> {
    let mut game = LinkTrade::new(
        [mon(PIKACHU, [THUNDERBOLT]), mon(ABRA, [TELEPORT])],
        mon(EEVEE, [TACKLE]),
    )?;
    assert_eq!(game.next_summary(Player, Opponent, 1)?.species, EEVEE);
    Ok(())
}
