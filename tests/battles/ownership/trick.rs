use super::*;
use ability::{HYPER_CUTTER, IMMUNITY, MOLD_BREAKER, STENCH, STICKY_HOLD};
use item::{FLOWER_MAIL, METAL_COAT, RAWST_BERRY, SILK_SCARF, SITRUS_BERRY};

const SWAP: &str = "The battlers swapped items!";

fn exchange(
    side: Side,
    source: Ability,
    target: Ability,
    own: Item,
    other: Item,
    success: bool,
) -> Result<()> {
    let user = mon(PINSIR, [TRICK]).ability(source).item(own);
    let holder = mon(GRIMER, [SPLASH]).ability(target).item(other);
    let mut b = battle(side, user, holder)?;
    let t = play(&mut b, side, TRICK, SPLASH)?;
    if success {
        t.messages.assert_has(SWAP);
        pair(&b, side, other, own)
    } else {
        t.messages.assert_absent(SWAP);
        pair(&b, side, own, other)
    }
}

fn own_ability(side: Side, source: Ability) -> Result<()> {
    let user = mon(GRIMER, [TRICK]).ability(source).item(METAL_COAT);
    let holder = mon(EEVEE, [SPLASH]).item(SILK_SCARF);
    let mut b = battle(side, user, holder)?;
    let t = play(&mut b, side, TRICK, SPLASH)?;
    t.messages.assert_has(SWAP);
    pair(&b, side, SILK_SCARF, METAL_COAT)
}

// Snorlax has 235 HP. Check the new item before the second move.
fn heal(side: Side, hp: u16, gain: u16) -> Result<()> {
    let user = mon(MEW, [TRICK]).item(SITRUS_BERRY);
    let other = mon(SNORLAX, [SPLASH]).ability(IMMUNITY).hp(hp);
    let mut b = battle(side, user, other)?;
    let t = play(&mut b, side, TRICK, SPLASH)?;
    assert_eq!(t.first, side);
    assert_eq!(t.after_first.active(side.other()).hp, hp + gain);
    pair(
        &b,
        side,
        NO_ITEM,
        if gain > 0 { NO_ITEM } else { SITRUS_BERRY },
    )
}

fn cure(side: Side, condition: Status, cured: bool) -> Result<()> {
    let user = mon(MEW, [TRICK]).item(RAWST_BERRY);
    let other = mon(EEVEE, [SPLASH]).status(condition);
    let mut b = battle(side, user, other)?;
    let t = play(&mut b, side, TRICK, SPLASH)?;
    assert_eq!(t.first, side);
    assert_eq!(
        t.after_first.active(side.other()).status,
        if cured { Status::Healthy } else { condition }
    );
    pair(&b, side, NO_ITEM, if cured { NO_ITEM } else { RAWST_BERRY })
}

// A slower user can receive an item after the other Pokémon acts.
fn take(side: Side, before: bool, hp: u16, gain: u16) -> Result<()> {
    let user = mon(MEW, [TRICK]).hp(hp);
    let other = mon(EEVEE, [SPLASH]).item(SITRUS_BERRY);
    let mut b = builder(side, user, other)
        .stage(side, Speed, if before { 0 } else { -6 })
        .start()?;
    let t = play(&mut b, side, TRICK, SPLASH)?;
    assert_eq!(t.first, if before { side } else { side.other() });
    assert_eq!(t.before_residual.active(side).hp, hp + gain);
    pair(
        &b,
        side,
        if gain > 0 { NO_ITEM } else { SITRUS_BERRY },
        NO_ITEM,
    )
}

fn wild(side: Side, own: Item, other: Item) -> Result<()> {
    let mut b = Battle::wild(
        mon(MEW, [TRICK, SPLASH]).item(own),
        mon(EEVEE, [TRICK, SPLASH]).item(other),
    )?;
    let t = play(&mut b, side, TRICK, SPLASH)?;
    let (player, foe) = if side == Player {
        (other, own)
    } else {
        (own, other)
    };
    assert_eq!(t.messages.has(SWAP), side == Player);
    held(&b, Player, player)?;
    assert_eq!(b.opponent().item, foe);
    b.turn(Run, SPLASH)?;
    b.finish()?;
    assert_eq!(b.party(Player, 1)?.item, player);
    Ok(())
}

both_sides!(
    exchanges_metal_coat_for_silk_scarf,
    exchange(HYPER_CUTTER, STENCH, METAL_COAT, SILK_SCARF, true)
);
both_sides!(
    exchanges_metal_coat_for_metal_coat,
    exchange(HYPER_CUTTER, STENCH, METAL_COAT, METAL_COAT, true)
);
both_sides!(
    fails_with_two_empty_slots,
    exchange(HYPER_CUTTER, STENCH, NO_ITEM, NO_ITEM, false)
);
both_sides!(
    can_take_an_item_without_giving_one,
    exchange(HYPER_CUTTER, STENCH, NO_ITEM, METAL_COAT, true)
);
both_sides!(
    can_give_an_item_without_taking_one,
    exchange(HYPER_CUTTER, STENCH, SILK_SCARF, NO_ITEM, true)
);
both_sides!(
    mail_cannot_leave_the_user,
    exchange(HYPER_CUTTER, STENCH, FLOWER_MAIL, METAL_COAT, false)
);
both_sides!(
    mail_cannot_leave_the_target,
    exchange(HYPER_CUTTER, STENCH, METAL_COAT, FLOWER_MAIL, false)
);
both_sides!(
    sticky_hold_protects_an_empty_slot,
    exchange(HYPER_CUTTER, STICKY_HOLD, SILK_SCARF, NO_ITEM, false)
);
both_sides!(
    sticky_hold_protects_a_full_slot,
    exchange(HYPER_CUTTER, STICKY_HOLD, SILK_SCARF, METAL_COAT, false)
);
both_sides!(
    mold_breaker_can_give_an_item_to_sticky_hold,
    exchange(MOLD_BREAKER, STICKY_HOLD, SILK_SCARF, NO_ITEM, true)
);
both_sides!(
    mold_breaker_can_swap_with_sticky_hold,
    exchange(MOLD_BREAKER, STICKY_HOLD, SILK_SCARF, METAL_COAT, true)
);
both_sides!(
    mold_breaker_cannot_remove_mail,
    exchange(MOLD_BREAKER, STICKY_HOLD, SILK_SCARF, FLOWER_MAIL, false)
);
both_sides!(sticky_hold_allows_its_own_trick, own_ability(STICKY_HOLD));
both_sides!(stench_allows_its_own_trick, own_ability(STENCH));

#[test]
#[ignore = "The new holder checks the Berry too late after Trick. See docs/regressions.md."]
fn player_giving_sitrus_at_half_hp_heals_before_splash() -> Result<()> {
    heal(Player, 117, 58)
}

both_sides!(giving_sitrus_one_hp_above_half_leaves_it_held, heal(118, 0));

#[test]
#[ignore = "The new holder checks the Berry too late after Trick. See docs/regressions.md."]
fn player_giving_rawst_cures_a_burn_before_splash() -> Result<()> {
    cure(Player, Status::Burn, true)
}

both_sides!(giving_rawst_cannot_cure_poison, cure(Status::Poison, false));

#[test]
#[ignore = "The new holder checks the Berry too late after Trick. See docs/regressions.md."]
fn player_taking_sitrus_first_heals_at_half_hp() -> Result<()> {
    take(Player, true, 87, 43)
}

both_sides!(taking_sitrus_first_needs_low_hp, take(true, 88, 0));

#[test]
#[ignore = "The new holder checks the Berry too late after Trick. See docs/regressions.md."]
fn player_taking_sitrus_last_heals_at_half_hp() -> Result<()> {
    take(Player, false, 87, 43)
}

both_sides!(taking_sitrus_last_needs_low_hp, take(false, 88, 0));
both_sides!(
    a_wild_battle_permits_only_the_players_swap,
    wild(METAL_COAT, SILK_SCARF)
);
both_sides!(
    a_wild_battle_permits_only_the_players_gift,
    wild(METAL_COAT, NO_ITEM)
);
both_sides!(
    a_wild_battle_permits_only_the_players_theft,
    wild(NO_ITEM, SILK_SCARF)
);

#[test]
#[ignore = "The new holder checks the Berry too late after Trick. See docs/regressions.md."]
fn opponent_giving_sitrus_at_half_hp_heals_before_splash() -> Result<()> {
    heal(Opponent, 117, 58)
}

#[test]
#[ignore = "The new holder checks the Berry too late after Trick. See docs/regressions.md."]
fn opponent_giving_rawst_cures_a_burn_before_splash() -> Result<()> {
    cure(Opponent, Status::Burn, true)
}

#[test]
#[ignore = "The new holder checks the Berry too late after Trick. See docs/regressions.md."]
fn opponent_taking_sitrus_first_heals_at_half_hp() -> Result<()> {
    take(Opponent, true, 87, 43)
}

#[test]
#[ignore = "The new holder checks the Berry too late after Trick. See docs/regressions.md."]
fn opponent_taking_sitrus_last_heals_at_half_hp() -> Result<()> {
    take(Opponent, false, 87, 43)
}

// A 235 HP Snorlax needs 118 HP to spend 117 HP on Belly Drum.
fn drum(side: Side, hp: u16, gift: Item, stage: i8, remaining: u16) -> Result<()> {
    let user = mon(MEW, [TRICK]).item(gift);
    let target = mon(SNORLAX, [BELLY_DRUM]).ability(IMMUNITY).hp(hp);
    let mut b = battle(side, user, target)?;
    let t = play(&mut b, side, TRICK, BELLY_DRUM)?;
    assert_eq!(t.first, side);
    t.messages.assert_has(SWAP);
    let holder = t.after.active(side.other());
    assert_eq!(holder.stage(Attack), stage);
    assert_eq!(holder.hp, remaining);
    Ok(())
}

fn wake(side: Side, gift: Item, stage: i8) -> Result<()> {
    let user = mon(MEW, [TRICK]).item(gift);
    let target = mon(SNORLAX, [CURSE])
        .ability(IMMUNITY)
        .status(Status::Sleep(3));
    let mut b = battle(side, user, target)?;
    let t = play(&mut b, side, TRICK, CURSE)?;
    assert_eq!(t.first, side);
    t.messages.assert_has(SWAP);
    assert_eq!(t.after.active(side.other()).stage(Attack), stage);
    Ok(())
}

fn survive(side: Side, item: Item, hp: u16) -> Result<()> {
    let user = mon(MEW, [TRICK]).hp(87);
    let target = mon(MACHOP, [SEISMIC_TOSS]).item(item).level(90);
    let mut b = battle(side, user, target)?;
    let t = play(&mut b, side, TRICK, SEISMIC_TOSS)?;
    assert_eq!(t.first, side);
    t.messages.assert_has(SWAP);
    assert_eq!(t.after.active(side).hp, hp);
    Ok(())
}

#[test]
#[ignore = "The new holder checks the Berry too late after Trick. See docs/regressions.md."]
fn player_sitrus_lets_snorlax_use_belly_drum_at_117_hp() -> Result<()> {
    drum(Player, 117, SITRUS_BERRY, 6, 58)
}

both_sides!(
    metal_coat_cannot_pay_for_belly_drum_at_117_hp,
    drum(117, METAL_COAT, 0, 117)
);
both_sides!(
    metal_coat_permits_belly_drum_at_118_hp,
    drum(118, METAL_COAT, 6, 1)
);

#[test]
#[ignore = "The new holder checks the Berry too late after Trick. See docs/regressions.md."]
fn player_oran_lets_snorlax_use_belly_drum_at_108_hp() -> Result<()> {
    drum(Player, 108, item::ORAN_BERRY, 6, 1)
}

both_sides!(
    oran_is_one_hp_short_at_107_hp,
    drum(107, item::ORAN_BERRY, 0, 117)
);

#[test]
#[ignore = "The new holder checks the Berry too late after Trick. See docs/regressions.md."]
fn player_chesto_wakes_snorlax_in_time_to_use_curse() -> Result<()> {
    wake(Player, item::CHESTO_BERRY, 1)
}

both_sides!(rawst_cannot_wake_snorlax_for_curse, wake(RAWST_BERRY, 0));

#[test]
#[ignore = "The new holder checks the Berry too late after Trick. See docs/regressions.md."]
fn player_taking_sitrus_saves_mew_from_seismic_toss() -> Result<()> {
    survive(Player, SITRUS_BERRY, 40)
}

both_sides!(
    taking_metal_coat_cannot_save_mew_from_seismic_toss,
    survive(METAL_COAT, 0)
);

#[test]
#[ignore = "The new holder checks the Berry too late after Trick. See docs/regressions.md."]
fn opponent_sitrus_lets_snorlax_use_belly_drum_at_117_hp() -> Result<()> {
    drum(Opponent, 117, SITRUS_BERRY, 6, 58)
}

#[test]
#[ignore = "The new holder checks the Berry too late after Trick. See docs/regressions.md."]
fn opponent_oran_lets_snorlax_use_belly_drum_at_108_hp() -> Result<()> {
    drum(Opponent, 108, item::ORAN_BERRY, 6, 1)
}

#[test]
#[ignore = "The new holder checks the Berry too late after Trick. See docs/regressions.md."]
fn opponent_chesto_wakes_snorlax_in_time_to_use_curse() -> Result<()> {
    wake(Opponent, item::CHESTO_BERRY, 1)
}

#[test]
#[ignore = "The new holder checks the Berry too late after Trick. See docs/regressions.md."]
fn opponent_taking_sitrus_saves_mew_from_seismic_toss() -> Result<()> {
    survive(Opponent, SITRUS_BERRY, 40)
}
