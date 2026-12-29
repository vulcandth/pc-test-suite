use super::*;
use crate::support::sides::both_sides;
use ability::{FLASH_FIRE, LEVITATE, STENCH};

// The side under test stays in the battle. Only the other trainer can switch.
fn other_team() -> [Mon; 2] {
    [
        mon(EEVEE, [BATON_PASS, SPLASH, EMBER, EARTHQUAKE]).level(20),
        mon(ONIX, [EARTHQUAKE, SPLASH]).level(20),
    ]
}

fn change(b: &mut Battle, side: Side, action: Action) -> Result<()> {
    let t = play(b, side, SPLASH, action)?;
    assert_eq!(t.after.active(side).slot, 1);
    let expected = if action == Action::Move(SPLASH) { 1 } else { 2 };
    assert_eq!(t.after.active(side.other()).slot, expected);
    Ok(())
}

fn ability(side: Side, action: Action) -> Result<()> {
    let user = mon(KOFFING, [SPLASH]).ability(LEVITATE);
    let mut b = battle(side, user, other_team())?;
    assert_eq!(b.state().active(side).ability, LEVITATE);
    change(&mut b, side, action)?;
    assert_eq!(b.state().active(side).ability, LEVITATE);
    Ok(())
}

fn earthquake(side: Side, action: Action, ability: Ability, immune: bool) -> Result<()> {
    let user = mon(KOFFING, [SPLASH]).ability(ability);
    let mut b = battle(side, user, other_team())?;
    change(&mut b, side, action)?;
    let t = play(&mut b, side, SPLASH, EARTHQUAKE)?;
    let before = t.before.active(side).hp;
    let after = t.after.active(side).hp;
    if immune {
        assert_eq!(after, before);
    } else {
        assert!(after < before);
    }
    Ok(())
}

fn fire(side: Side, action: Action) -> Result<()> {
    let user = mon(FLAREON, [SPLASH]).ability(FLASH_FIRE);
    let mut b = battle(side, user, other_team())?;
    let t = play(&mut b, side, SPLASH, EMBER)?;
    assert!(t.after.active(side).flash_fire_active());
    change(&mut b, side, action)?;
    assert!(b.state().active(side).flash_fire_active());
    Ok(())
}

both_sides!(
    keeps_levitate_when_the_foe_switches,
    ability(switch(2)),
    ignore_player = "A switch changes the other side's battle state. See docs/regressions.md."
);

both_sides!(
    avoids_earthquake_when_the_foe_switches,
    earthquake(switch(2), LEVITATE, true),
    ignore_player = "A switch changes the other side's battle state. See docs/regressions.md."
);

both_sides!(
    takes_earthquake_with_stench_when_the_foe_switches,
    earthquake(switch(2), STENCH, false)
);

both_sides!(
    keeps_flash_fire_bonus_when_the_foe_switches,
    fire(switch(2)),
    ignore_opponent = "A switch changes the other side's battle state. See docs/regressions.md."
);

both_sides!(
    keeps_levitate_when_the_foe_uses_baton_pass,
    ability(BATON_PASS.into()),
    ignore_player = "A switch changes the other side's battle state. See docs/regressions.md."
);

both_sides!(
    avoids_earthquake_when_the_foe_uses_baton_pass,
    earthquake(BATON_PASS.into(), LEVITATE, true),
    ignore_player = "A switch changes the other side's battle state. See docs/regressions.md."
);

both_sides!(
    takes_earthquake_with_stench_when_the_foe_uses_baton_pass,
    earthquake(BATON_PASS.into(), STENCH, false)
);

both_sides!(
    keeps_flash_fire_bonus_when_the_foe_uses_baton_pass,
    fire(BATON_PASS.into()),
    ignore_opponent = "A switch changes the other side's battle state. See docs/regressions.md."
);

both_sides!(keeps_levitate_when_the_foe_stays_in, ability(SPLASH.into()));

both_sides!(
    avoids_earthquake_when_the_foe_stays_in,
    earthquake(SPLASH.into(), LEVITATE, true)
);

both_sides!(
    takes_earthquake_with_stench_when_the_foe_stays_in,
    earthquake(SPLASH.into(), STENCH, false)
);

both_sides!(
    keeps_flash_fire_bonus_when_the_foe_stays_in,
    fire(SPLASH.into())
);
