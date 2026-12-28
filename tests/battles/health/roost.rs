use super::*;
use types::{FLYING, NORMAL, POISON, PSYCHIC, UNKNOWN_T};

fn ground(
    side: Side,
    species: Species,
    original: [Type; 2],
    during: [Type; 2],
    action: Move,
    full: bool,
) -> Result<()> {
    let mut user = mon(species, [ROOST, RECOVER, SPLASH]);
    if !full {
        user = user.hp(40);
    }
    let other = mon(SANDSHREW, [EARTHQUAKE]).level(20);
    let mut b = battle(side, user, other)?;
    let t = play(&mut b, side, action, EARTHQUAKE)?;
    assert_eq!(t.first, side);
    assert_eq!(t.before.active(side).types, original);
    assert_eq!(t.after_first.active(side).types, during);
    assert_eq!(t.hits.len(), usize::from(!during.contains(&FLYING)));
    assert_eq!(t.after.active(side).types, original);
    let next = play(&mut b, side, SPLASH, EARTHQUAKE)?;
    assert_eq!(next.hits.len(), usize::from(!original.contains(&FLYING)));
    Ok(())
}

fn pure(side: Side, movement: Move, during: Type, hit: bool) -> Result<()> {
    let user = mon(PORYGON, [CONVERSION, ROOST, RECOVER, SPLASH])
        .hp(40)
        .ability(ability::ANALYTIC);
    let mut b = battle(side, user, mon(SANDSHREW, [SPLASH, EARTHQUAKE]).level(20))?;
    if side == Player {
        b.choose_move(ROOST);
    }
    let setup = play(&mut b, side, CONVERSION, SPLASH)?;
    assert_eq!(setup.after.active(side).types, [FLYING; 2]);
    let t = play(&mut b, side, movement, EARTHQUAKE)?;
    assert_eq!(t.first, side);
    assert_eq!(t.after_first.active(side).types, [during; 2]);
    assert_eq!(t.hits.len(), usize::from(hit));
    assert_eq!(t.after.active(side).types, [FLYING; 2]);
    Ok(())
}

both_sides!(
    pidgeot_after_roost,
    ground(PIDGEOT, [NORMAL, FLYING], [NORMAL, UNKNOWN_T], ROOST, false)
);
both_sides!(
    pidgeot_after_recover,
    ground(PIDGEOT, [NORMAL, FLYING], [NORMAL, FLYING], RECOVER, false)
);
both_sides!(
    pidgeot_after_roost_at_full_hp,
    ground(PIDGEOT, [NORMAL, FLYING], [NORMAL, FLYING], ROOST, true)
);
both_sides!(
    crobat_after_roost,
    ground(CROBAT, [POISON, FLYING], [POISON, UNKNOWN_T], ROOST, false)
);
both_sides!(
    crobat_after_recover,
    ground(CROBAT, [POISON, FLYING], [POISON, FLYING], RECOVER, false)
);
both_sides!(
    crobat_after_roost_at_full_hp,
    ground(CROBAT, [POISON, FLYING], [POISON, FLYING], ROOST, true)
);
both_sides!(
    mew_after_roost,
    ground(MEW, [PSYCHIC; 2], [PSYCHIC; 2], ROOST, false)
);
both_sides!(
    mew_after_recover,
    ground(MEW, [PSYCHIC; 2], [PSYCHIC; 2], RECOVER, false)
);
both_sides!(
    mew_after_roost_at_full_hp,
    ground(MEW, [PSYCHIC; 2], [PSYCHIC; 2], ROOST, true)
);
both_sides!(
    a_pure_flying_type_becomes_normal_for_one_turn,
    pure(ROOST, NORMAL, true)
);
both_sides!(
    a_pure_flying_type_keeps_its_immunity_with_recover,
    pure(RECOVER, FLYING, false)
);
