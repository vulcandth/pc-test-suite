use super::*;
use ability::{SHED_SKIN, SYNCHRONIZE, TECHNICIAN, UNNERVE};
use item::ORAN_BERRY;

// Mew can learn all three moves. Skill Swap gives it the ability of the target.
// The weather moves have no effect on the damage from Seismic Toss or Explosion.
fn swap(side: Side, species: Species, source: Ability, berry: Item, reply: Move) -> Result<()> {
    let user = mon(MEW, [SKILL_SWAP, SEISMIC_TOSS, EXPLOSION]).ability(SYNCHRONIZE);
    let hp = if species == EKANS { 100 } else { 120 };
    let holder = mon(species, [SUNNY_DAY, RAIN_DANCE, ENDURE, PROTECT])
        .ability(source)
        .hp(hp)
        .item(berry);
    let mut b = battle(side, user, holder)?;
    let first = play(&mut b, side, SKILL_SWAP, SUNNY_DAY)?;
    assert_eq!(first.after.active(side).ability, source);
    assert_eq!(first.after.active(side.other()).ability, SYNCHRONIZE);
    let second = play(&mut b, side, SEISMIC_TOSS, RAIN_DANCE)?;
    assert_eq!(
        second.first,
        if species == EKANS { side } else { side.other() }
    );
    assert_eq!(second.hits[0].damage(), 50);
    held(
        &b,
        side.other(),
        if source == UNNERVE { berry } else { NO_ITEM },
    )?;

    let t = play(&mut b, side, EXPLOSION, reply)?;
    assert_eq!(t.after.active(side).hp, 0);
    let target = t.after.active(side.other());
    let before = hp - 50 + if berry == ORAN_BERRY { 10 } else { 0 };
    let expected = match reply {
        PROTECT => before,
        ENDURE => 1,
        _ => 0,
    };
    assert_eq!(target.hp, expected);
    held(&b, side.other(), NO_ITEM)?;
    if reply == PROTECT {
        assert!(t.hits.is_empty());
    } else {
        assert_eq!(t.hits.len(), 1);
        let hit = t.hits[0];
        assert_eq!(hit.user, side);
        assert_eq!(hit.movement, EXPLOSION);
        assert_eq!(hit.target, side.other());
        assert_eq!(hit.hp_before, before);
        assert_eq!(hit.hp_after, expected);
    }
    Ok(())
}

// Both sides start at full HP. Only Mew's Speed stage changes between +0 and -2.
fn full_hp(side: Side, source: Ability, speed: i8) -> Result<()> {
    let mew = mon(MEW, [SKILL_SWAP, EXPLOSION]).ability(SYNCHRONIZE);
    let ekans = mon(EKANS, [SUNNY_DAY, RAIN_DANCE]).ability(source);
    let mut b = builder(side, mew, ekans)
        .stage(side, Speed, speed)
        .start()?;
    let t = play(&mut b, side, SKILL_SWAP, SUNNY_DAY)?;
    assert_eq!(t.first, if speed == 0 { side } else { side.other() });
    assert_eq!(t.after.active(side).ability, source);
    assert_eq!(t.after.active(side.other()).hp, 110);
    let t = play(&mut b, side, EXPLOSION, RAIN_DANCE)?;
    assert_eq!(t.after.active(side).hp, 0);
    assert_eq!(t.after.active(side.other()).hp, 0);
    assert_eq!(t.hits[0].user, side);
    assert_eq!(t.hits[0].movement, EXPLOSION);
    Ok(())
}

both_sides!(
    faster_mew_with_shed_skin_knocks_out_full_health_ekans,
    full_hp(SHED_SKIN, 0)
);
both_sides!(
    slower_mew_with_shed_skin_knocks_out_full_health_ekans,
    full_hp(SHED_SKIN, -2)
);
both_sides!(
    faster_mew_with_unnerve_respects_protect,
    swap(EKANS, UNNERVE, ORAN_BERRY, PROTECT)
);
both_sides!(
    faster_mew_with_shed_skin_damages_a_target_without_a_berry,
    swap(EKANS, SHED_SKIN, NO_ITEM, SUNNY_DAY)
);
both_sides!(
    faster_mew_with_shed_skin_damages_the_berry_holder,
    swap(EKANS, SHED_SKIN, ORAN_BERRY, SUNNY_DAY)
);
both_sides!(
    faster_mew_with_shed_skin_respects_endure,
    swap(EKANS, SHED_SKIN, ORAN_BERRY, ENDURE)
);
both_sides!(
    faster_mew_with_shed_skin_respects_protect,
    swap(EKANS, SHED_SKIN, ORAN_BERRY, PROTECT)
);
both_sides!(
    slower_mew_with_unnerve_damages_a_target_without_a_berry,
    swap(PERSIAN, UNNERVE, NO_ITEM, SUNNY_DAY)
);
both_sides!(
    slower_mew_with_unnerve_damages_the_berry_holder,
    swap(PERSIAN, UNNERVE, ORAN_BERRY, SUNNY_DAY)
);
both_sides!(
    slower_mew_with_unnerve_respects_endure,
    swap(PERSIAN, UNNERVE, ORAN_BERRY, ENDURE)
);
both_sides!(
    slower_mew_with_unnerve_respects_protect,
    swap(PERSIAN, UNNERVE, ORAN_BERRY, PROTECT)
);
both_sides!(
    slower_mew_with_technician_damages_a_target_without_a_berry,
    swap(PERSIAN, TECHNICIAN, NO_ITEM, SUNNY_DAY)
);
both_sides!(
    slower_mew_with_technician_damages_the_berry_holder,
    swap(PERSIAN, TECHNICIAN, ORAN_BERRY, SUNNY_DAY)
);
both_sides!(
    slower_mew_with_technician_respects_endure,
    swap(PERSIAN, TECHNICIAN, ORAN_BERRY, ENDURE)
);
both_sides!(
    slower_mew_with_technician_respects_protect,
    swap(PERSIAN, TECHNICIAN, ORAN_BERRY, PROTECT)
);

#[test]
#[ignore = "Explosion selects the wrong target after Unnerve ends. See docs/regressions.md."]
fn player_faster_mew_with_unnerve_knocks_out_full_health_ekans() -> Result<()> {
    full_hp(Player, UNNERVE, 0)
}

#[test]
#[ignore = "Explosion selects the wrong target after Unnerve ends. See docs/regressions.md."]
fn player_slower_mew_with_unnerve_knocks_out_full_health_ekans() -> Result<()> {
    full_hp(Player, UNNERVE, -2)
}

#[test]
#[ignore = "Explosion selects the wrong target after Unnerve ends. See docs/regressions.md."]
fn opponent_faster_mew_with_unnerve_knocks_out_full_health_ekans() -> Result<()> {
    full_hp(Opponent, UNNERVE, 0)
}

#[test]
#[ignore = "Explosion selects the wrong target after Unnerve ends. See docs/regressions.md."]
fn opponent_slower_mew_with_unnerve_knocks_out_full_health_ekans() -> Result<()> {
    full_hp(Opponent, UNNERVE, -2)
}

#[test]
#[ignore = "Explosion selects the wrong target after Unnerve ends. See docs/regressions.md."]
fn player_faster_mew_with_unnerve_damages_a_target_without_a_berry() -> Result<()> {
    swap(Player, EKANS, UNNERVE, NO_ITEM, SUNNY_DAY)
}

#[test]
#[ignore = "Explosion selects the wrong target after Unnerve ends. See docs/regressions.md."]
fn player_faster_mew_with_unnerve_damages_the_berry_holder() -> Result<()> {
    swap(Player, EKANS, UNNERVE, ORAN_BERRY, SUNNY_DAY)
}

#[test]
#[ignore = "Explosion selects the wrong target after Unnerve ends. See docs/regressions.md."]
fn player_faster_mew_with_unnerve_respects_endure() -> Result<()> {
    swap(Player, EKANS, UNNERVE, ORAN_BERRY, ENDURE)
}

#[test]
#[ignore = "Explosion selects the wrong target after Unnerve ends. See docs/regressions.md."]
fn opponent_faster_mew_with_unnerve_damages_a_target_without_a_berry() -> Result<()> {
    swap(Opponent, EKANS, UNNERVE, NO_ITEM, SUNNY_DAY)
}

#[test]
#[ignore = "Explosion selects the wrong target after Unnerve ends. See docs/regressions.md."]
fn opponent_faster_mew_with_unnerve_damages_the_berry_holder() -> Result<()> {
    swap(Opponent, EKANS, UNNERVE, ORAN_BERRY, SUNNY_DAY)
}

#[test]
#[ignore = "Explosion selects the wrong target after Unnerve ends. See docs/regressions.md."]
fn opponent_faster_mew_with_unnerve_respects_endure() -> Result<()> {
    swap(Opponent, EKANS, UNNERVE, ORAN_BERRY, ENDURE)
}
