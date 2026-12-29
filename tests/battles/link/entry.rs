use super::*;
use ability::{LEVITATE, STENCH};

// Read each copy before either console sends a move.
fn lead(side: Side, local: bool) -> Result<()> {
    let user = mon(KOFFING, [SPLASH]).ability(LEVITATE);
    let b = start(side, user, mon(ONIX, [EARTHQUAKE]))?;
    let koffing = if local {
        b.state(side).player
    } else {
        b.state(side.other()).opponent
    };
    assert_eq!(koffing.species, KOFFING);
    assert_eq!(koffing.ability, LEVITATE);
    Ok(())
}

both_sides!(
    local_koffing_starts_with_levitate,
    lead(true),
    ignore_player = "The consoles have different ability records. See docs/regressions.md."
);
both_sides!(remote_koffing_starts_with_levitate, lead(false));

// A changed ability can cause different HP on the two consoles.
fn ground(side: Side, ability: Ability, immune: bool) -> Result<()> {
    let user = mon(KOFFING, [SPLASH]).ability(ability);
    let mut b = start(side, user, mon(ONIX, [EARTHQUAKE]).level(20))?;
    let t = play(&mut b, side, SPLASH, EARTHQUAKE)?;
    let local = t.view(side);
    let remote = t.view(side.other());
    assert_eq!(local.after.player.hp, remote.after.opponent.hp);
    if immune {
        assert_eq!(local.after.player.hp, local.before.player.hp);
    } else {
        assert!(local.after.player.hp < local.before.player.hp);
    }
    Ok(())
}

both_sides!(
    levitate_stops_earthquake_on_both_consoles,
    ground(LEVITATE, true),
    ignore_player = "The consoles have different ability records. See docs/regressions.md."
);
both_sides!(
    earthquake_hits_stench_on_both_consoles,
    ground(STENCH, false)
);
