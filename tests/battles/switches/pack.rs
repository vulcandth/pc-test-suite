use super::*;
use item::{EJECT_PACK, NO_ITEM, WHITE_HERB};

// A stat decrease can leave the final stage at or above zero.
fn drop(side: Side, held: Item, first: Move, stage: i8, used: bool) -> Result<()> {
    let user = [mon(MEW, [first]).item(held), mon(MAGIKARP, [SPLASH])];
    let mut b = battle(side, user, mon(SNORLAX, [GROWL]))?;
    let t = play(&mut b, side, first, GROWL)?;
    assert_eq!(t.first, side);
    assert_eq!(t.after_first.active(side).stage(Attack), stage);
    let changed = held == EJECT_PACK && used;
    assert_eq!(t.after.active(side).slot, if changed { 2 } else { 1 });
    assert_eq!(b.party(side, 1)?.item, if used { NO_ITEM } else { held });
    if !changed {
        assert_eq!(t.after.active(side).stage(Attack), (stage - 1).max(0));
    }
    Ok(())
}

fn benefit(side: Side, ability: Ability, used: bool) -> Result<()> {
    let user = mon(SHUCKLE, [SPLASH]).ability(ability).item(EJECT_PACK);
    let mut b = battle(side, [user, mon(EEVEE, [SPLASH])], mon(MEW, [GROWL]))?;
    let t = play(&mut b, side, SPLASH, GROWL)?;
    assert_eq!(t.after.active(side).slot, if used { 2 } else { 1 });
    assert_eq!(
        b.party(side, 1)?.item,
        if used { NO_ITEM } else { EJECT_PACK }
    );
    Ok(())
}

fn entrance(side: Side, ability: Ability, used: bool) -> Result<()> {
    let lead = mon(TENTACOOL, [SPLASH]).ability(ability).item(EJECT_PACK);
    let foe = mon(GYARADOS, [SPLASH]).ability(ability::INTIMIDATE);
    let b = battle(side, [lead, mon(EEVEE, [SPLASH])], foe)?;
    assert_eq!(b.state().active(side).slot, if used { 2 } else { 1 });
    assert_eq!(
        b.party(side, 1)?.item,
        if used { NO_ITEM } else { EJECT_PACK }
    );
    Ok(())
}

fn cost(side: Side, movement: Move, reserve: bool, used: bool) -> Result<()> {
    let mut team = vec![mon(MEW, [movement]).level(35).item(EJECT_PACK)];
    if reserve {
        team.push(mon(EEVEE, [SPLASH]));
    }
    let mut b = battle(side, team, mon(SNORLAX, [SPLASH]))?;
    let t = play(&mut b, side, movement, SPLASH)?;
    assert_eq!(t.after.active(side).slot, if used { 2 } else { 1 });
    assert_eq!(
        b.party(side, 1)?.item,
        if used { NO_ITEM } else { EJECT_PACK }
    );
    Ok(())
}

#[test]
fn player_eject_pack_activates_from_zero_to_minus_one() -> Result<()> {
    drop(Player, EJECT_PACK, SPLASH, 0, true)
}

#[test]
#[ignore = "Eject Pack requires a negative stage in the game. See docs/regressions.md."]
fn player_eject_pack_activates_from_plus_one_to_zero() -> Result<()> {
    drop(Player, EJECT_PACK, GROWTH, 1, true)
}

#[test]
#[ignore = "Eject Pack requires a negative stage in the game. See docs/regressions.md."]
fn player_eject_pack_activates_from_plus_two_to_plus_one() -> Result<()> {
    drop(Player, EJECT_PACK, SWORDS_DANCE, 2, true)
}

#[test]
fn player_white_herb_activates_from_zero_to_minus_one() -> Result<()> {
    drop(Player, WHITE_HERB, SPLASH, 0, true)
}

#[test]
fn player_white_herb_stays_from_plus_one_to_zero() -> Result<()> {
    drop(Player, WHITE_HERB, GROWTH, 1, false)
}

#[test]
fn player_white_herb_stays_from_plus_two_to_plus_one() -> Result<()> {
    drop(Player, WHITE_HERB, SWORDS_DANCE, 2, false)
}

#[test]
fn player_contrary_blocks_eject_pack_after_growl() -> Result<()> {
    benefit(Player, ability::CONTRARY, false)
}

#[test]
fn player_gluttony_allows_eject_pack_after_growl() -> Result<()> {
    benefit(Player, ability::GLUTTONY, true)
}

#[test]
fn player_clear_body_blocks_eject_pack_on_entry() -> Result<()> {
    entrance(Player, ability::CLEAR_BODY, false)
}

#[test]
fn player_intimidate_activates_eject_pack_on_entry() -> Result<()> {
    entrance(Player, ability::LIQUID_OOZE, true)
}

#[test]
fn player_close_combat_activates_eject_pack() -> Result<()> {
    cost(Player, CLOSE_COMBAT, true, true)
}

#[test]
fn player_close_combat_keeps_eject_pack_without_a_reserve() -> Result<()> {
    cost(Player, CLOSE_COMBAT, false, false)
}

#[test]
fn player_curse_activates_eject_pack() -> Result<()> {
    cost(Player, CURSE, true, true)
}

#[test]
fn player_curse_keeps_eject_pack_without_a_reserve() -> Result<()> {
    cost(Player, CURSE, false, false)
}

#[test]
fn player_shell_smash_activates_eject_pack() -> Result<()> {
    cost(Player, SHELL_SMASH, true, true)
}

#[test]
fn player_shell_smash_keeps_eject_pack_without_a_reserve() -> Result<()> {
    cost(Player, SHELL_SMASH, false, false)
}

#[test]
fn player_swords_dance_keeps_eject_pack_without_a_drop() -> Result<()> {
    cost(Player, SWORDS_DANCE, true, false)
}

#[test]
fn opponent_eject_pack_activates_from_zero_to_minus_one() -> Result<()> {
    drop(Opponent, EJECT_PACK, SPLASH, 0, true)
}

#[test]
#[ignore = "Eject Pack requires a negative stage in the game. See docs/regressions.md."]
fn opponent_eject_pack_activates_from_plus_one_to_zero() -> Result<()> {
    drop(Opponent, EJECT_PACK, GROWTH, 1, true)
}

#[test]
#[ignore = "Eject Pack requires a negative stage in the game. See docs/regressions.md."]
fn opponent_eject_pack_activates_from_plus_two_to_plus_one() -> Result<()> {
    drop(Opponent, EJECT_PACK, SWORDS_DANCE, 2, true)
}

#[test]
fn opponent_white_herb_activates_from_zero_to_minus_one() -> Result<()> {
    drop(Opponent, WHITE_HERB, SPLASH, 0, true)
}

#[test]
fn opponent_white_herb_stays_from_plus_one_to_zero() -> Result<()> {
    drop(Opponent, WHITE_HERB, GROWTH, 1, false)
}

#[test]
fn opponent_white_herb_stays_from_plus_two_to_plus_one() -> Result<()> {
    drop(Opponent, WHITE_HERB, SWORDS_DANCE, 2, false)
}

#[test]
fn opponent_contrary_blocks_eject_pack_after_growl() -> Result<()> {
    benefit(Opponent, ability::CONTRARY, false)
}

#[test]
fn opponent_gluttony_allows_eject_pack_after_growl() -> Result<()> {
    benefit(Opponent, ability::GLUTTONY, true)
}

#[test]
fn opponent_clear_body_blocks_eject_pack_on_entry() -> Result<()> {
    entrance(Opponent, ability::CLEAR_BODY, false)
}

#[test]
fn opponent_intimidate_activates_eject_pack_on_entry() -> Result<()> {
    entrance(Opponent, ability::LIQUID_OOZE, true)
}

#[test]
fn opponent_close_combat_activates_eject_pack() -> Result<()> {
    cost(Opponent, CLOSE_COMBAT, true, true)
}

#[test]
fn opponent_close_combat_keeps_eject_pack_without_a_reserve() -> Result<()> {
    cost(Opponent, CLOSE_COMBAT, false, false)
}

#[test]
fn opponent_curse_activates_eject_pack() -> Result<()> {
    cost(Opponent, CURSE, true, true)
}

#[test]
fn opponent_curse_keeps_eject_pack_without_a_reserve() -> Result<()> {
    cost(Opponent, CURSE, false, false)
}

#[test]
fn opponent_shell_smash_activates_eject_pack() -> Result<()> {
    cost(Opponent, SHELL_SMASH, true, true)
}

#[test]
fn opponent_shell_smash_keeps_eject_pack_without_a_reserve() -> Result<()> {
    cost(Opponent, SHELL_SMASH, false, false)
}

#[test]
fn opponent_swords_dance_keeps_eject_pack_without_a_drop() -> Result<()> {
    cost(Opponent, SWORDS_DANCE, true, false)
}
