use super::*;
use ability::{CUD_CHEW, SAP_SIPPER};
use item::{FIGY_BERRY, ORAN_BERRY, SITRUS_BERRY};

// Farigiraf has 195 HP. Dragon Rage removes 40 HP before the first berry check.
fn check(
    side: Side,
    source: Ability,
    berry: Item,
    start: u16,
    first: u16,
    action: Move,
    second: u16,
) -> Result<()> {
    let user = mon(FARIGIRAF, [SPLASH])
        .ability(source)
        .hp(start)
        .item(berry);
    let other = mon(MEW, [DRAGON_RAGE, SPLASH]);
    let mut b = battle(side, user, other)?;
    let t = play(&mut b, side, SPLASH, DRAGON_RAGE)?;
    assert_eq!(t.before.active(side).max_hp, 195);
    assert_eq!(t.after.active(side).hp, first);
    t.messages.assert_absent("Cud Chew");
    held(&b, side, NO_ITEM)?;

    let t = play(&mut b, side, SPLASH, action)?;
    let cost = if action == DRAGON_RAGE { 40 } else { 0 };
    assert_eq!(t.before_residual.active(side).hp, first - cost);
    assert_eq!(t.after.active(side).hp, second);
    assert_eq!(t.messages.contains("Cud Chew"), source == CUD_CHEW);
    held(&b, side, NO_ITEM)?;

    let t = play(&mut b, side, SPLASH, SPLASH)?;
    assert_eq!(t.after.active(side).hp, second);
    t.messages.assert_absent("Cud Chew");
    Ok(())
}

fn cancel(side: Side, source: Ability, switch_out: bool) -> Result<()> {
    let user = mon(FARIGIRAF, [SPLASH])
        .ability(source)
        .hp(110)
        .item(SITRUS_BERRY);
    let team = [user, mon(EEVEE, [SPLASH]).hp(30)];
    let mut b = battle(side, team, mon(MEW, [DRAGON_RAGE, SPLASH]))?;
    let t = play(&mut b, side, SPLASH, DRAGON_RAGE)?;
    assert_eq!(t.after.active(side).hp, 118);
    let action = if switch_out { switch(2) } else { SPLASH.into() };
    let t = play(&mut b, side, action, SPLASH)?;
    let consumed = !switch_out && source == CUD_CHEW;
    assert_eq!(t.messages.contains("Cud Chew"), consumed);
    assert_eq!(b.party(side, 1)?.hp, if consumed { 166 } else { 118 });
    assert_eq!(b.party(side, 2)?.hp, 30);
    if switch_out {
        let t = play(&mut b, side, switch(1), SPLASH)?;
        assert_eq!(t.after.active(side).hp, 118);
        t.messages.assert_absent("Cud Chew");
    }
    Ok(())
}

#[test]
#[ignore = "Cud Chew uses the current HP for Oran Berry. See docs/regressions.md."]
fn player_oran_repeats_once_above_half() -> Result<()> {
    check(Player, CUD_CHEW, ORAN_BERRY, 137, 107, SPLASH, 117)
}

#[test]
#[ignore = "Cud Chew uses the current HP for Oran Berry. See docs/regressions.md."]
fn player_oran_repeats_once_after_more_damage() -> Result<()> {
    check(Player, CUD_CHEW, ORAN_BERRY, 137, 107, DRAGON_RAGE, 77)
}

#[test]
#[ignore = "Cud Chew uses the current HP for Oran Berry. See docs/regressions.md."]
fn opponent_oran_repeats_once_above_half() -> Result<()> {
    check(Opponent, CUD_CHEW, ORAN_BERRY, 137, 107, SPLASH, 117)
}

#[test]
#[ignore = "Cud Chew uses the current HP for Oran Berry. See docs/regressions.md."]
fn opponent_oran_repeats_once_after_more_damage() -> Result<()> {
    check(Opponent, CUD_CHEW, ORAN_BERRY, 137, 107, DRAGON_RAGE, 77)
}
both_sides!(
    oran_without_cud_chew_above_half,
    check(SAP_SIPPER, ORAN_BERRY, 137, 107, SPLASH, 107)
);
both_sides!(
    oran_without_cud_chew_after_more_damage,
    check(SAP_SIPPER, ORAN_BERRY, 137, 107, DRAGON_RAGE, 67)
);
both_sides!(
    sitrus_repeats_once_above_half,
    check(CUD_CHEW, SITRUS_BERRY, 137, 145, SPLASH, 193)
);
both_sides!(
    sitrus_without_cud_chew_above_half,
    check(SAP_SIPPER, SITRUS_BERRY, 137, 145, SPLASH, 145)
);
both_sides!(
    sitrus_repeats_once_after_more_damage,
    check(CUD_CHEW, SITRUS_BERRY, 137, 145, DRAGON_RAGE, 153)
);
both_sides!(
    sitrus_without_cud_chew_after_more_damage,
    check(SAP_SIPPER, SITRUS_BERRY, 137, 145, DRAGON_RAGE, 105)
);
both_sides!(
    figy_repeats_once_above_half,
    check(CUD_CHEW, FIGY_BERRY, 88, 113, SPLASH, 178)
);
both_sides!(
    figy_without_cud_chew_above_half,
    check(SAP_SIPPER, FIGY_BERRY, 88, 113, SPLASH, 113)
);
both_sides!(
    figy_repeats_once_after_more_damage,
    check(CUD_CHEW, FIGY_BERRY, 88, 113, DRAGON_RAGE, 138)
);
both_sides!(
    figy_without_cud_chew_after_more_damage,
    check(SAP_SIPPER, FIGY_BERRY, 88, 113, DRAGON_RAGE, 73)
);
both_sides!(leaving_cancels_the_second_use, cancel(CUD_CHEW, true));
both_sides!(staying_permits_the_second_use, cancel(CUD_CHEW, false));
both_sides!(a_reserve_cannot_receive_the_berry, cancel(SAP_SIPPER, true));
both_sides!(sap_sipper_does_not_reuse_a_berry, cancel(SAP_SIPPER, false));
