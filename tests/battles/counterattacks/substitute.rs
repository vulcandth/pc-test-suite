use super::*;
use ability::{INFILTRATOR, INNER_FOCUS};

// A substitute with 66 HP can take less than, exactly, or more than its HP.
fn incoming(side: Side, reply: Move, attack: Move, level: u8, setup: Move) -> Result<()> {
    let user = mon(WOBBUFFET, [setup, reply]);
    let mut b = battle(side, user, mon(SNORLAX, [SPLASH, attack]).level(level))?;
    play(&mut b, side, setup, SPLASH)?;
    let t = play(&mut b, side, reply, attack)?;
    if setup == SUBSTITUTE {
        assert_eq!(t.before.active(side).substitute_hp, 66);
        let hit = t.hits_by(side.other()).next().expect("incoming hit");
        assert!(hit.hit_substitute);
        assert_eq!(hit.substitute_damage(), 66.min(u16::from(level)));
        assert_eq!(hit.damage(), 0);
        failed(&t, side);
    } else {
        assert_eq!(one_hit(&t, side), u16::from(level));
        answer(&t, side, 2 * u16::from(level));
    }
    Ok(())
}

fn bypass(side: Side, reply: Move, attack: Move, ability: Ability, direct: bool) -> Result<()> {
    let user = mon(WOBBUFFET, [SUBSTITUTE, reply]);
    let other = mon(CROBAT, [SPLASH, attack]).ability(ability);
    let mut b = battle(side, user, other)?;
    play(&mut b, side, SUBSTITUTE, SPLASH)?;
    let t = play(&mut b, side, reply, attack)?;
    assert_eq!(t.before.active(side).substitute_hp, 66);
    if direct {
        assert_eq!(one_hit(&t, side), 50);
        assert_eq!(t.after.active(side).substitute_hp, 66);
        answer(&t, side, 100);
    } else {
        assert_eq!(t.after.active(side).substitute_hp, 16);
        failed(&t, side);
    }
    Ok(())
}

fn outgoing(side: Side, reply: Move, attack: Move, ability: Ability, direct: bool) -> Result<()> {
    let user = mon(CROBAT, [SPLASH, reply]).ability(ability);
    let other = mon(MEW, [SUBSTITUTE, attack]);
    let mut b = battle(side, user, other)?;
    play(&mut b, side, SPLASH, SUBSTITUTE)?;
    let t = play(&mut b, side, reply, attack)?;
    assert_eq!(one_hit(&t, side), 50);
    let shield = t.before.active(side.other()).substitute_hp;
    assert!(shield > 0 && shield < 100);
    let hit = t.hits_by(side).next().expect("reply");
    assert_eq!(hit.hit_substitute, !direct);
    assert_eq!(
        t.after.active(side.other()).substitute_hp,
        if direct { shield } else { 0 }
    );
    answer(&t, side, if direct { 100 } else { 0 });
    Ok(())
}

#[test]
#[ignore = "The game returns damage to a substitute. See docs/regressions.md."]
fn player_counter_fails_when_the_substitute_survives() -> Result<()> {
    incoming(Player, COUNTER, SEISMIC_TOSS, 65, SUBSTITUTE)
}

#[test]
#[ignore = "The game returns damage to a substitute. See docs/regressions.md."]
fn player_counter_fails_when_the_substitute_takes_exact_damage() -> Result<()> {
    incoming(Player, COUNTER, SEISMIC_TOSS, 66, SUBSTITUTE)
}

#[test]
#[ignore = "The game returns damage to a substitute. See docs/regressions.md."]
fn player_counter_fails_when_the_substitute_takes_excess_damage() -> Result<()> {
    incoming(Player, COUNTER, SEISMIC_TOSS, 67, SUBSTITUTE)
}

both_sides!(
    counter_returns_the_direct_hit,
    incoming(COUNTER, SEISMIC_TOSS, 66, SPLASH)
);
both_sides!(
    counter_returns_a_hit_through_the_users_substitute,
    bypass(COUNTER, SEISMIC_TOSS, INFILTRATOR, true)
);

#[test]
#[ignore = "The game returns damage to a substitute. See docs/regressions.md."]
fn player_counter_cannot_return_a_hit_on_the_users_substitute() -> Result<()> {
    bypass(Player, COUNTER, SEISMIC_TOSS, INNER_FOCUS, false)
}

both_sides!(
    counter_hits_the_attacker_through_a_substitute,
    outgoing(COUNTER, SEISMIC_TOSS, INFILTRATOR, true)
);
both_sides!(
    counter_breaks_the_attackers_substitute,
    outgoing(COUNTER, SEISMIC_TOSS, INNER_FOCUS, false)
);

#[test]
#[ignore = "The game returns damage to a substitute. See docs/regressions.md."]
fn player_mirror_coat_fails_when_the_substitute_survives() -> Result<()> {
    incoming(Player, MIRROR_COAT, NIGHT_SHADE, 65, SUBSTITUTE)
}

#[test]
#[ignore = "The game returns damage to a substitute. See docs/regressions.md."]
fn player_mirror_coat_fails_when_the_substitute_takes_exact_damage() -> Result<()> {
    incoming(Player, MIRROR_COAT, NIGHT_SHADE, 66, SUBSTITUTE)
}

#[test]
#[ignore = "The game returns damage to a substitute. See docs/regressions.md."]
fn player_mirror_coat_fails_when_the_substitute_takes_excess_damage() -> Result<()> {
    incoming(Player, MIRROR_COAT, NIGHT_SHADE, 67, SUBSTITUTE)
}

both_sides!(
    mirror_coat_returns_the_direct_hit,
    incoming(MIRROR_COAT, NIGHT_SHADE, 66, SPLASH)
);
both_sides!(
    mirror_coat_returns_a_hit_through_the_users_substitute,
    bypass(MIRROR_COAT, NIGHT_SHADE, INFILTRATOR, true)
);

#[test]
#[ignore = "The game returns damage to a substitute. See docs/regressions.md."]
fn player_mirror_coat_cannot_return_a_hit_on_the_users_substitute() -> Result<()> {
    bypass(Player, MIRROR_COAT, NIGHT_SHADE, INNER_FOCUS, false)
}

both_sides!(
    mirror_coat_hits_the_attacker_through_a_substitute,
    outgoing(MIRROR_COAT, NIGHT_SHADE, INFILTRATOR, true)
);
both_sides!(
    mirror_coat_breaks_the_attackers_substitute,
    outgoing(MIRROR_COAT, NIGHT_SHADE, INNER_FOCUS, false)
);

#[test]
#[ignore = "The game returns damage to a substitute. See docs/regressions.md."]
fn opponent_counter_fails_when_the_substitute_survives() -> Result<()> {
    incoming(Opponent, COUNTER, SEISMIC_TOSS, 65, SUBSTITUTE)
}

#[test]
#[ignore = "The game returns damage to a substitute. See docs/regressions.md."]
fn opponent_counter_fails_when_the_substitute_takes_exact_damage() -> Result<()> {
    incoming(Opponent, COUNTER, SEISMIC_TOSS, 66, SUBSTITUTE)
}

#[test]
#[ignore = "The game returns damage to a substitute. See docs/regressions.md."]
fn opponent_counter_fails_when_the_substitute_takes_excess_damage() -> Result<()> {
    incoming(Opponent, COUNTER, SEISMIC_TOSS, 67, SUBSTITUTE)
}

#[test]
#[ignore = "The game returns damage to a substitute. See docs/regressions.md."]
fn opponent_counter_cannot_return_a_hit_on_the_users_substitute() -> Result<()> {
    bypass(Opponent, COUNTER, SEISMIC_TOSS, INNER_FOCUS, false)
}

#[test]
#[ignore = "The game returns damage to a substitute. See docs/regressions.md."]
fn opponent_mirror_coat_fails_when_the_substitute_survives() -> Result<()> {
    incoming(Opponent, MIRROR_COAT, NIGHT_SHADE, 65, SUBSTITUTE)
}

#[test]
#[ignore = "The game returns damage to a substitute. See docs/regressions.md."]
fn opponent_mirror_coat_fails_when_the_substitute_takes_exact_damage() -> Result<()> {
    incoming(Opponent, MIRROR_COAT, NIGHT_SHADE, 66, SUBSTITUTE)
}

#[test]
#[ignore = "The game returns damage to a substitute. See docs/regressions.md."]
fn opponent_mirror_coat_fails_when_the_substitute_takes_excess_damage() -> Result<()> {
    incoming(Opponent, MIRROR_COAT, NIGHT_SHADE, 67, SUBSTITUTE)
}

#[test]
#[ignore = "The game returns damage to a substitute. See docs/regressions.md."]
fn opponent_mirror_coat_cannot_return_a_hit_on_the_users_substitute() -> Result<()> {
    bypass(Opponent, MIRROR_COAT, NIGHT_SHADE, INNER_FOCUS, false)
}
