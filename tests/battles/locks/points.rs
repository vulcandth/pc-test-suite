use super::*;

fn start(side: Side, movement: Move, upgrades: u8, maximum: u8) -> Result<()> {
    let user = mon(EEVEE, [GROWL, TACKLE, WATER_GUN, movement]).pp_ups(movement, upgrades);
    let b = battle(side, user, mon(SNORLAX, [SPLASH]))?;
    let active = b.state().active(side);
    assert_eq!(active.pp(movement), maximum);
    assert_eq!(active.pp_ups(movement), upgrades);
    assert_eq!(active.pp_ups(GROWL), 0);
    assert_eq!(b.party(side, 1)?.pp_ups(movement), upgrades);
    Ok(())
}

#[test]
fn player_splash_has_40_pp_with_0_upgrades() -> Result<()> {
    start(Player, SPLASH, 0, 40)
}

#[test]
fn player_splash_has_47_pp_with_1_upgrades() -> Result<()> {
    start(Player, SPLASH, 1, 47)
}

#[test]
fn player_splash_has_54_pp_with_2_upgrades() -> Result<()> {
    start(Player, SPLASH, 2, 54)
}

#[test]
fn player_splash_has_61_pp_with_3_upgrades() -> Result<()> {
    start(Player, SPLASH, 3, 61)
}

#[test]
fn player_fire_blast_has_5_pp_with_0_upgrades() -> Result<()> {
    start(Player, FIRE_BLAST, 0, 5)
}

#[test]
fn player_fire_blast_has_6_pp_with_1_upgrades() -> Result<()> {
    start(Player, FIRE_BLAST, 1, 6)
}

#[test]
fn player_fire_blast_has_7_pp_with_2_upgrades() -> Result<()> {
    start(Player, FIRE_BLAST, 2, 7)
}

#[test]
fn player_fire_blast_has_8_pp_with_3_upgrades() -> Result<()> {
    start(Player, FIRE_BLAST, 3, 8)
}

#[test]
fn player_leer_has_30_pp_with_0_upgrades() -> Result<()> {
    start(Player, LEER, 0, 30)
}

#[test]
fn player_leer_has_36_pp_with_1_upgrades() -> Result<()> {
    start(Player, LEER, 1, 36)
}

#[test]
fn player_leer_has_42_pp_with_2_upgrades() -> Result<()> {
    start(Player, LEER, 2, 42)
}

#[test]
fn player_leer_has_48_pp_with_3_upgrades() -> Result<()> {
    start(Player, LEER, 3, 48)
}

#[test]
fn opponent_splash_has_40_pp_with_0_upgrades() -> Result<()> {
    start(Opponent, SPLASH, 0, 40)
}

#[test]
fn opponent_splash_has_47_pp_with_1_upgrades() -> Result<()> {
    start(Opponent, SPLASH, 1, 47)
}

#[test]
fn opponent_splash_has_54_pp_with_2_upgrades() -> Result<()> {
    start(Opponent, SPLASH, 2, 54)
}

#[test]
fn opponent_splash_has_61_pp_with_3_upgrades() -> Result<()> {
    start(Opponent, SPLASH, 3, 61)
}

#[test]
fn opponent_fire_blast_has_5_pp_with_0_upgrades() -> Result<()> {
    start(Opponent, FIRE_BLAST, 0, 5)
}

#[test]
fn opponent_fire_blast_has_6_pp_with_1_upgrades() -> Result<()> {
    start(Opponent, FIRE_BLAST, 1, 6)
}

#[test]
fn opponent_fire_blast_has_7_pp_with_2_upgrades() -> Result<()> {
    start(Opponent, FIRE_BLAST, 2, 7)
}

#[test]
fn opponent_fire_blast_has_8_pp_with_3_upgrades() -> Result<()> {
    start(Opponent, FIRE_BLAST, 3, 8)
}

#[test]
fn opponent_leer_has_30_pp_with_0_upgrades() -> Result<()> {
    start(Opponent, LEER, 0, 30)
}

#[test]
fn opponent_leer_has_36_pp_with_1_upgrades() -> Result<()> {
    start(Opponent, LEER, 1, 36)
}

#[test]
fn opponent_leer_has_42_pp_with_2_upgrades() -> Result<()> {
    start(Opponent, LEER, 2, 42)
}

#[test]
fn opponent_leer_has_48_pp_with_3_upgrades() -> Result<()> {
    start(Opponent, LEER, 3, 48)
}

fn leppa(side: Side, upgrades: u8, pp: u8, held: Item, expected: u8, after: Item) -> Result<()> {
    let user = mon(MEW, [GROWL, SPLASH, WATER_GUN, FIRE_BLAST])
        .item(held)
        .pp_ups(FIRE_BLAST, upgrades)
        .pp(FIRE_BLAST, pp)
        .pp_ups(WATER_GUN, 1);
    let mut b = battle(side, user, mon(SNORLAX, [SPLASH]))?;
    b.accuracy_roll(side, 0);
    let t = play(&mut b, side, FIRE_BLAST, SPLASH)?;
    let active = t.after.active(side);
    assert_eq!(active.pp(FIRE_BLAST), expected);
    assert_eq!(active.pp_ups(FIRE_BLAST), upgrades);
    assert_eq!(active.pp(WATER_GUN), 30);
    assert_eq!(active.pp_ups(WATER_GUN), 1);
    assert_eq!(active.item, after);
    let party = b.party(side, 1)?;
    assert_eq!(party.pp(FIRE_BLAST), expected);
    assert_eq!(party.pp_ups(FIRE_BLAST), upgrades);
    Ok(())
}

#[test]
fn player_leppa_restores_5_pp_and_keeps_0_upgrades() -> Result<()> {
    leppa(Player, 0, 1, item::LEPPA_BERRY, 5, item::NO_ITEM)
}

#[test]
fn player_leppa_restores_6_pp_and_keeps_1_upgrades() -> Result<()> {
    leppa(Player, 1, 1, item::LEPPA_BERRY, 6, item::NO_ITEM)
}

#[test]
fn player_leppa_restores_7_pp_and_keeps_2_upgrades() -> Result<()> {
    leppa(Player, 2, 1, item::LEPPA_BERRY, 7, item::NO_ITEM)
}

#[test]
fn player_leppa_restores_8_pp_and_keeps_3_upgrades() -> Result<()> {
    leppa(Player, 3, 1, item::LEPPA_BERRY, 8, item::NO_ITEM)
}

#[test]
fn player_leppa_waits_at_one_pp_with_three_upgrades() -> Result<()> {
    leppa(Player, 3, 2, item::LEPPA_BERRY, 1, item::LEPPA_BERRY)
}

#[test]
fn player_last_pp_preserves_three_upgrades_without_a_berry() -> Result<()> {
    leppa(Player, 3, 1, item::NO_ITEM, 0, item::NO_ITEM)
}

#[test]
fn opponent_leppa_restores_5_pp_and_keeps_0_upgrades() -> Result<()> {
    leppa(Opponent, 0, 1, item::LEPPA_BERRY, 5, item::NO_ITEM)
}

#[test]
fn opponent_leppa_restores_6_pp_and_keeps_1_upgrades() -> Result<()> {
    leppa(Opponent, 1, 1, item::LEPPA_BERRY, 6, item::NO_ITEM)
}

#[test]
fn opponent_leppa_restores_7_pp_and_keeps_2_upgrades() -> Result<()> {
    leppa(Opponent, 2, 1, item::LEPPA_BERRY, 7, item::NO_ITEM)
}

#[test]
fn opponent_leppa_restores_8_pp_and_keeps_3_upgrades() -> Result<()> {
    leppa(Opponent, 3, 1, item::LEPPA_BERRY, 8, item::NO_ITEM)
}

#[test]
fn opponent_leppa_waits_at_one_pp_with_three_upgrades() -> Result<()> {
    leppa(Opponent, 3, 2, item::LEPPA_BERRY, 1, item::LEPPA_BERRY)
}

#[test]
fn opponent_last_pp_preserves_three_upgrades_without_a_berry() -> Result<()> {
    leppa(Opponent, 3, 1, item::NO_ITEM, 0, item::NO_ITEM)
}

fn supply(item: Item, selected: bool, pp: u8, expected: u8, other: u8) -> Result<()> {
    let user = mon(MEW, [TACKLE, SPLASH])
        .pp_ups(TACKLE, 1)
        .pp(TACKLE, 40)
        .pp(SPLASH, pp)
        .pp_ups(SPLASH, 3);
    let mut b = Battle::builder(user, mon(SNORLAX, [SPLASH]))
        .bag([(item, 1)])
        .start()?;
    if selected {
        b.choose_move(SPLASH);
    }
    b.turn(use_item(item), SPLASH)?;
    assert_eq!(b.quantity(item)?, 0);
    assert_eq!(b.player().pp(SPLASH), expected);
    assert_eq!(b.player().pp_ups(SPLASH), 3);
    assert_eq!(b.player().pp(TACKLE), other);
    assert_eq!(b.player().pp_ups(TACKLE), 1);
    assert_eq!(b.party(Player, 1)?.pp(SPLASH), expected);
    Ok(())
}

#[test]
fn ether_restores_ten_above_base_pp() -> Result<()> {
    supply(item::ETHER, true, 42, 52, 40)
}

#[test]
fn ether_stops_at_61_pp() -> Result<()> {
    supply(item::ETHER, true, 52, 61, 40)
}

#[test]
fn max_ether_restores_only_the_selected_move() -> Result<()> {
    supply(item::MAX_ETHER, true, 42, 61, 40)
}

#[test]
fn elixir_respects_both_upgraded_limits() -> Result<()> {
    supply(item::ELIXIR, false, 52, 61, 42)
}

#[test]
fn elixir_restores_ten_when_the_limit_permits() -> Result<()> {
    supply(item::ELIXIR, false, 42, 52, 42)
}

#[test]
fn max_elixir_restores_both_upgraded_moves() -> Result<()> {
    supply(item::MAX_ELIXIR, false, 0, 61, 42)
}
