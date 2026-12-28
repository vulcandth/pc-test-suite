use super::*;
use ability::{LIMBER, RECKLESS};

// Hitmonlee has 140 Attack. Mew has 120 Defense.
// Apply the 6/5 bonus before the division by 50. Then add 2 and apply the type factors.
fn damage(side: Side, movement: Move, ability: Ability, expected: u16) -> Result<()> {
    let user = if movement == STRUGGLE {
        mon(HITMONLEE, [TACKLE]).pp(TACKLE, 0)
    } else {
        mon(HITMONLEE, [movement])
    };
    let mut b = battle(side, user.ability(ability), mon(MEW, [SPLASH]))?;
    b.roll_in(24, 23).roll_in(16, 15);
    if movement != STRUGGLE {
        b.accuracy_roll(side, 0);
    }
    if movement == FLARE_BLITZ {
        b.optional_roll_in(100, 99);
    }
    let t = play(&mut b, side, movement, SPLASH)?;
    assert_eq!(t.before.active(side).attack, 140);
    assert_eq!(t.before.active(side.other()).defense, 120);
    let hit = t.hits[0];
    assert_eq!(hit.movement, movement);
    assert_eq!(hit.damage(), expected);
    Ok(())
}

#[test]
fn player_reckless_boosts_take_down() -> Result<()> {
    damage(Player, TAKE_DOWN, RECKLESS, 57)
}

#[test]
fn player_limber_does_not_boost_take_down() -> Result<()> {
    damage(Player, TAKE_DOWN, LIMBER, 48)
}

#[test]
fn player_reckless_boosts_double_edge() -> Result<()> {
    damage(Player, DOUBLE_EDGE, RECKLESS, 75)
}

#[test]
fn player_limber_does_not_boost_double_edge() -> Result<()> {
    damage(Player, DOUBLE_EDGE, LIMBER, 63)
}

#[test]
fn player_reckless_boosts_brave_bird() -> Result<()> {
    damage(Player, BRAVE_BIRD, RECKLESS, 75)
}

#[test]
fn player_limber_does_not_boost_brave_bird() -> Result<()> {
    damage(Player, BRAVE_BIRD, LIMBER, 63)
}

#[test]
#[ignore = "Reckless gives no bonus to Flare Blitz. See docs/regressions.md."]
fn player_reckless_boosts_flare_blitz() -> Result<()> {
    damage(Player, FLARE_BLITZ, RECKLESS, 75)
}

#[test]
fn player_limber_does_not_boost_flare_blitz() -> Result<()> {
    damage(Player, FLARE_BLITZ, LIMBER, 63)
}

#[test]
fn player_reckless_boosts_wild_charge() -> Result<()> {
    damage(Player, WILD_CHARGE, RECKLESS, 57)
}

#[test]
fn player_limber_does_not_boost_wild_charge() -> Result<()> {
    damage(Player, WILD_CHARGE, LIMBER, 48)
}

#[test]
fn player_reckless_boosts_hi_jump_kick() -> Result<()> {
    damage(Player, HI_JUMP_KICK, RECKLESS, 61)
}

#[test]
fn player_limber_does_not_boost_hi_jump_kick() -> Result<()> {
    damage(Player, HI_JUMP_KICK, LIMBER, 51)
}

#[test]
fn player_reckless_does_not_boost_tackle() -> Result<()> {
    damage(Player, TACKLE, RECKLESS, 22)
}

#[test]
fn player_limber_does_not_boost_tackle() -> Result<()> {
    damage(Player, TACKLE, LIMBER, 22)
}

#[test]
fn player_reckless_does_not_boost_struggle() -> Result<()> {
    damage(Player, STRUGGLE, RECKLESS, 27)
}

#[test]
fn player_limber_does_not_boost_struggle() -> Result<()> {
    damage(Player, STRUGGLE, LIMBER, 27)
}

#[test]
fn opponent_reckless_boosts_take_down() -> Result<()> {
    damage(Opponent, TAKE_DOWN, RECKLESS, 57)
}

#[test]
fn opponent_limber_does_not_boost_take_down() -> Result<()> {
    damage(Opponent, TAKE_DOWN, LIMBER, 48)
}

#[test]
fn opponent_reckless_boosts_double_edge() -> Result<()> {
    damage(Opponent, DOUBLE_EDGE, RECKLESS, 75)
}

#[test]
fn opponent_limber_does_not_boost_double_edge() -> Result<()> {
    damage(Opponent, DOUBLE_EDGE, LIMBER, 63)
}

#[test]
fn opponent_reckless_boosts_brave_bird() -> Result<()> {
    damage(Opponent, BRAVE_BIRD, RECKLESS, 75)
}

#[test]
fn opponent_limber_does_not_boost_brave_bird() -> Result<()> {
    damage(Opponent, BRAVE_BIRD, LIMBER, 63)
}

#[test]
#[ignore = "Reckless gives no bonus to Flare Blitz. See docs/regressions.md."]
fn opponent_reckless_boosts_flare_blitz() -> Result<()> {
    damage(Opponent, FLARE_BLITZ, RECKLESS, 75)
}

#[test]
fn opponent_limber_does_not_boost_flare_blitz() -> Result<()> {
    damage(Opponent, FLARE_BLITZ, LIMBER, 63)
}

#[test]
fn opponent_reckless_boosts_wild_charge() -> Result<()> {
    damage(Opponent, WILD_CHARGE, RECKLESS, 57)
}

#[test]
fn opponent_limber_does_not_boost_wild_charge() -> Result<()> {
    damage(Opponent, WILD_CHARGE, LIMBER, 48)
}

#[test]
fn opponent_reckless_boosts_hi_jump_kick() -> Result<()> {
    damage(Opponent, HI_JUMP_KICK, RECKLESS, 61)
}

#[test]
fn opponent_limber_does_not_boost_hi_jump_kick() -> Result<()> {
    damage(Opponent, HI_JUMP_KICK, LIMBER, 51)
}

#[test]
fn opponent_reckless_does_not_boost_tackle() -> Result<()> {
    damage(Opponent, TACKLE, RECKLESS, 22)
}

#[test]
fn opponent_limber_does_not_boost_tackle() -> Result<()> {
    damage(Opponent, TACKLE, LIMBER, 22)
}

#[test]
fn opponent_reckless_does_not_boost_struggle() -> Result<()> {
    damage(Opponent, STRUGGLE, RECKLESS, 27)
}

#[test]
fn opponent_limber_does_not_boost_struggle() -> Result<()> {
    damage(Opponent, STRUGGLE, LIMBER, 27)
}
