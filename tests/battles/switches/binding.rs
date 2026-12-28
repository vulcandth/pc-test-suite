use super::*;

fn pair(side: Side, movement: Move) -> Result<Battle> {
    let lead = mon(MEW, [SPLASH, SUBSTITUTE, RAPID_SPIN]);
    let target = mon(SNORLAX, [movement, SPLASH])
        .level(20)
        .item(item::GRIP_CLAW);
    battle(side, [lead, mon(MAGIKARP, [SPLASH])], target)
}

// No Guard removes the accuracy roll from this comparison.
fn first(side: Side, movement: Move, defense: Move, check_hit: bool) -> Result<()> {
    let target = mon(MEW, [SPLASH, SUBSTITUTE]);
    let attacker = mon(MACHOP, [movement])
        .level(20)
        .ability(ability::NO_GUARD)
        .item(item::GRIP_CLAW);
    let mut b = battle(side, target, attacker)?;
    let t = play(&mut b, side, defense, movement)?;
    assert_eq!(t.first, side);
    let behind = defense == SUBSTITUTE;
    if check_hit {
        assert_eq!(t.hits.len(), 1);
        let hit = &t.hits[0];
        assert_eq!(hit.hit_substitute, behind);
        assert_eq!(hit.substitute_damage() > 0, behind);
        assert_eq!(hit.damage() > 0, !behind);
    } else {
        assert_eq!(t.after.active(side).wrap_turns, if behind { 0 } else { 6 });
    }
    Ok(())
}

fn bypass(side: Side, movement: Move, ability: Ability, trapped: bool) -> Result<()> {
    let target = mon(MEW, [SUBSTITUTE]);
    let attacker = mon(CROBAT, [movement])
        .level(20)
        .ability(ability)
        .item(item::GRIP_CLAW);
    let mut b = battle(side, target, attacker)?;
    if trapped {
        b.accuracy_roll(side.other(), 0);
    }
    let t = play(&mut b, side, SUBSTITUTE, movement)?;
    assert_eq!(t.first, side);
    let user = t.after.active(side);
    assert!(user.behind_substitute());
    assert_eq!(user.wrap_turns, if trapped { 6 } else { 0 });
    let loss = t.before_residual.active(side).hp - user.hp;
    assert_eq!(loss, if trapped { user.max_hp / 8 } else { 0 });
    Ok(())
}

fn next(side: Side, movement: Move, defense: Move) -> Result<(Battle, Turn)> {
    let mut b = pair(side, movement)?;
    b.accuracy_roll(side.other(), 0);
    let t = play(&mut b, side, SPLASH, movement)?;
    assert_eq!(t.after.active(side).wrap_turns, 6);
    let t = play(&mut b, side, defense, SPLASH)?;
    assert_eq!(
        t.after.active(side).behind_substitute(),
        defense == SUBSTITUTE
    );
    Ok((b, t))
}

fn turns(side: Side, movement: Move, defense: Move, left: u8) -> Result<()> {
    let (b, t) = next(side, movement, defense)?;
    assert_eq!(t.after.active(side).wrap_turns, left);
    assert_eq!(b.check_action(side, switch(2)).is_ok(), left == 0);
    Ok(())
}

fn damage(side: Side, movement: Move, defense: Move, expected: bool) -> Result<()> {
    let (_b, t) = next(side, movement, defense)?;
    let user = t.after.active(side);
    let lost = t.before_residual.active(side).hp - user.hp;
    assert_eq!(lost, if expected { user.max_hp / 8 } else { 0 });
    Ok(())
}

#[test]
fn player_wrap_cannot_start_through_a_substitute() -> Result<()> {
    first(Player, WRAP, SUBSTITUTE, false)
}

#[test]
fn player_wrap_starts_against_an_exposed_member() -> Result<()> {
    first(Player, WRAP, SPLASH, false)
}

#[test]
fn player_wrap_ends_when_the_target_uses_substitute() -> Result<()> {
    turns(Player, WRAP, SUBSTITUTE, 0)
}

#[test]
fn player_wrap_keeps_the_target_trapped_after_splash() -> Result<()> {
    turns(Player, WRAP, SPLASH, 5)
}

#[test]
fn player_rapid_spin_releases_the_target_of_wrap() -> Result<()> {
    turns(Player, WRAP, RAPID_SPIN, 0)
}

#[test]
fn player_wrap_damage_ends_when_the_target_uses_substitute() -> Result<()> {
    damage(Player, WRAP, SUBSTITUTE, false)
}

#[test]
fn player_wrap_still_damages_the_target_after_splash() -> Result<()> {
    damage(Player, WRAP, SPLASH, true)
}

#[test]
fn player_rapid_spin_ends_wrap_damage() -> Result<()> {
    damage(Player, WRAP, RAPID_SPIN, false)
}

#[test]
fn player_fire_spin_cannot_start_through_a_substitute() -> Result<()> {
    first(Player, FIRE_SPIN, SUBSTITUTE, false)
}

#[test]
fn player_fire_spin_starts_against_an_exposed_member() -> Result<()> {
    first(Player, FIRE_SPIN, SPLASH, false)
}

#[test]
fn player_fire_spin_ends_when_the_target_uses_substitute() -> Result<()> {
    turns(Player, FIRE_SPIN, SUBSTITUTE, 0)
}

#[test]
fn player_fire_spin_keeps_the_target_trapped_after_splash() -> Result<()> {
    turns(Player, FIRE_SPIN, SPLASH, 5)
}

#[test]
fn player_rapid_spin_releases_the_target_of_fire_spin() -> Result<()> {
    turns(Player, FIRE_SPIN, RAPID_SPIN, 0)
}

#[test]
fn player_fire_spin_damage_ends_when_the_target_uses_substitute() -> Result<()> {
    damage(Player, FIRE_SPIN, SUBSTITUTE, false)
}

#[test]
fn player_fire_spin_still_damages_the_target_after_splash() -> Result<()> {
    damage(Player, FIRE_SPIN, SPLASH, true)
}

#[test]
fn player_rapid_spin_ends_fire_spin_damage() -> Result<()> {
    damage(Player, FIRE_SPIN, RAPID_SPIN, false)
}

#[test]
fn player_whirlpool_cannot_start_through_a_substitute() -> Result<()> {
    first(Player, WHIRLPOOL, SUBSTITUTE, false)
}

#[test]
fn player_whirlpool_starts_against_an_exposed_member() -> Result<()> {
    first(Player, WHIRLPOOL, SPLASH, false)
}

#[test]
fn player_whirlpool_ends_when_the_target_uses_substitute() -> Result<()> {
    turns(Player, WHIRLPOOL, SUBSTITUTE, 0)
}

#[test]
fn player_whirlpool_keeps_the_target_trapped_after_splash() -> Result<()> {
    turns(Player, WHIRLPOOL, SPLASH, 5)
}

#[test]
fn player_rapid_spin_releases_the_target_of_whirlpool() -> Result<()> {
    turns(Player, WHIRLPOOL, RAPID_SPIN, 0)
}

#[test]
fn player_whirlpool_damage_ends_when_the_target_uses_substitute() -> Result<()> {
    damage(Player, WHIRLPOOL, SUBSTITUTE, false)
}

#[test]
fn player_whirlpool_still_damages_the_target_after_splash() -> Result<()> {
    damage(Player, WHIRLPOOL, SPLASH, true)
}

#[test]
fn player_rapid_spin_ends_whirlpool_damage() -> Result<()> {
    damage(Player, WHIRLPOOL, RAPID_SPIN, false)
}

#[test]
#[ignore = "A binding move does not damage the substitute. See docs/regressions.md."]
fn player_wrap_damages_the_substitute() -> Result<()> {
    first(Player, WRAP, SUBSTITUTE, true)
}

#[test]
fn player_wrap_hits_an_exposed_target() -> Result<()> {
    first(Player, WRAP, SPLASH, true)
}

#[test]
fn player_infiltrator_keeps_wrap_damage_behind_a_substitute() -> Result<()> {
    bypass(Player, WRAP, ability::INFILTRATOR, true)
}

#[test]
fn player_inner_focus_cannot_start_wrap_behind_a_substitute() -> Result<()> {
    bypass(Player, WRAP, ability::INNER_FOCUS, false)
}

#[test]
#[ignore = "A binding move does not damage the substitute. See docs/regressions.md."]
fn player_fire_spin_damages_the_substitute() -> Result<()> {
    first(Player, FIRE_SPIN, SUBSTITUTE, true)
}

#[test]
fn player_fire_spin_hits_an_exposed_target() -> Result<()> {
    first(Player, FIRE_SPIN, SPLASH, true)
}

#[test]
fn player_infiltrator_keeps_fire_spin_damage_behind_a_substitute() -> Result<()> {
    bypass(Player, FIRE_SPIN, ability::INFILTRATOR, true)
}

#[test]
fn player_inner_focus_cannot_start_fire_spin_behind_a_substitute() -> Result<()> {
    bypass(Player, FIRE_SPIN, ability::INNER_FOCUS, false)
}

#[test]
#[ignore = "A binding move does not damage the substitute. See docs/regressions.md."]
fn player_whirlpool_damages_the_substitute() -> Result<()> {
    first(Player, WHIRLPOOL, SUBSTITUTE, true)
}

#[test]
fn player_whirlpool_hits_an_exposed_target() -> Result<()> {
    first(Player, WHIRLPOOL, SPLASH, true)
}

#[test]
fn player_infiltrator_keeps_whirlpool_damage_behind_a_substitute() -> Result<()> {
    bypass(Player, WHIRLPOOL, ability::INFILTRATOR, true)
}

#[test]
fn player_inner_focus_cannot_start_whirlpool_behind_a_substitute() -> Result<()> {
    bypass(Player, WHIRLPOOL, ability::INNER_FOCUS, false)
}

#[test]
fn opponent_wrap_cannot_start_through_a_substitute() -> Result<()> {
    first(Opponent, WRAP, SUBSTITUTE, false)
}

#[test]
fn opponent_wrap_starts_against_an_exposed_member() -> Result<()> {
    first(Opponent, WRAP, SPLASH, false)
}

#[test]
fn opponent_wrap_ends_when_the_target_uses_substitute() -> Result<()> {
    turns(Opponent, WRAP, SUBSTITUTE, 0)
}

#[test]
fn opponent_wrap_keeps_the_target_trapped_after_splash() -> Result<()> {
    turns(Opponent, WRAP, SPLASH, 5)
}

#[test]
fn opponent_rapid_spin_releases_the_target_of_wrap() -> Result<()> {
    turns(Opponent, WRAP, RAPID_SPIN, 0)
}

#[test]
fn opponent_wrap_damage_ends_when_the_target_uses_substitute() -> Result<()> {
    damage(Opponent, WRAP, SUBSTITUTE, false)
}

#[test]
fn opponent_wrap_still_damages_the_target_after_splash() -> Result<()> {
    damage(Opponent, WRAP, SPLASH, true)
}

#[test]
fn opponent_rapid_spin_ends_wrap_damage() -> Result<()> {
    damage(Opponent, WRAP, RAPID_SPIN, false)
}

#[test]
fn opponent_fire_spin_cannot_start_through_a_substitute() -> Result<()> {
    first(Opponent, FIRE_SPIN, SUBSTITUTE, false)
}

#[test]
fn opponent_fire_spin_starts_against_an_exposed_member() -> Result<()> {
    first(Opponent, FIRE_SPIN, SPLASH, false)
}

#[test]
fn opponent_fire_spin_ends_when_the_target_uses_substitute() -> Result<()> {
    turns(Opponent, FIRE_SPIN, SUBSTITUTE, 0)
}

#[test]
fn opponent_fire_spin_keeps_the_target_trapped_after_splash() -> Result<()> {
    turns(Opponent, FIRE_SPIN, SPLASH, 5)
}

#[test]
fn opponent_rapid_spin_releases_the_target_of_fire_spin() -> Result<()> {
    turns(Opponent, FIRE_SPIN, RAPID_SPIN, 0)
}

#[test]
fn opponent_fire_spin_damage_ends_when_the_target_uses_substitute() -> Result<()> {
    damage(Opponent, FIRE_SPIN, SUBSTITUTE, false)
}

#[test]
fn opponent_fire_spin_still_damages_the_target_after_splash() -> Result<()> {
    damage(Opponent, FIRE_SPIN, SPLASH, true)
}

#[test]
fn opponent_rapid_spin_ends_fire_spin_damage() -> Result<()> {
    damage(Opponent, FIRE_SPIN, RAPID_SPIN, false)
}

#[test]
fn opponent_whirlpool_cannot_start_through_a_substitute() -> Result<()> {
    first(Opponent, WHIRLPOOL, SUBSTITUTE, false)
}

#[test]
fn opponent_whirlpool_starts_against_an_exposed_member() -> Result<()> {
    first(Opponent, WHIRLPOOL, SPLASH, false)
}

#[test]
fn opponent_whirlpool_ends_when_the_target_uses_substitute() -> Result<()> {
    turns(Opponent, WHIRLPOOL, SUBSTITUTE, 0)
}

#[test]
fn opponent_whirlpool_keeps_the_target_trapped_after_splash() -> Result<()> {
    turns(Opponent, WHIRLPOOL, SPLASH, 5)
}

#[test]
fn opponent_rapid_spin_releases_the_target_of_whirlpool() -> Result<()> {
    turns(Opponent, WHIRLPOOL, RAPID_SPIN, 0)
}

#[test]
fn opponent_whirlpool_damage_ends_when_the_target_uses_substitute() -> Result<()> {
    damage(Opponent, WHIRLPOOL, SUBSTITUTE, false)
}

#[test]
fn opponent_whirlpool_still_damages_the_target_after_splash() -> Result<()> {
    damage(Opponent, WHIRLPOOL, SPLASH, true)
}

#[test]
fn opponent_rapid_spin_ends_whirlpool_damage() -> Result<()> {
    damage(Opponent, WHIRLPOOL, RAPID_SPIN, false)
}

#[test]
#[ignore = "A binding move does not damage the substitute. See docs/regressions.md."]
fn opponent_wrap_damages_the_substitute() -> Result<()> {
    first(Opponent, WRAP, SUBSTITUTE, true)
}

#[test]
fn opponent_wrap_hits_an_exposed_target() -> Result<()> {
    first(Opponent, WRAP, SPLASH, true)
}

#[test]
fn opponent_infiltrator_keeps_wrap_damage_behind_a_substitute() -> Result<()> {
    bypass(Opponent, WRAP, ability::INFILTRATOR, true)
}

#[test]
fn opponent_inner_focus_cannot_start_wrap_behind_a_substitute() -> Result<()> {
    bypass(Opponent, WRAP, ability::INNER_FOCUS, false)
}

#[test]
#[ignore = "A binding move does not damage the substitute. See docs/regressions.md."]
fn opponent_fire_spin_damages_the_substitute() -> Result<()> {
    first(Opponent, FIRE_SPIN, SUBSTITUTE, true)
}

#[test]
fn opponent_fire_spin_hits_an_exposed_target() -> Result<()> {
    first(Opponent, FIRE_SPIN, SPLASH, true)
}

#[test]
fn opponent_infiltrator_keeps_fire_spin_damage_behind_a_substitute() -> Result<()> {
    bypass(Opponent, FIRE_SPIN, ability::INFILTRATOR, true)
}

#[test]
fn opponent_inner_focus_cannot_start_fire_spin_behind_a_substitute() -> Result<()> {
    bypass(Opponent, FIRE_SPIN, ability::INNER_FOCUS, false)
}

#[test]
#[ignore = "A binding move does not damage the substitute. See docs/regressions.md."]
fn opponent_whirlpool_damages_the_substitute() -> Result<()> {
    first(Opponent, WHIRLPOOL, SUBSTITUTE, true)
}

#[test]
fn opponent_whirlpool_hits_an_exposed_target() -> Result<()> {
    first(Opponent, WHIRLPOOL, SPLASH, true)
}

#[test]
fn opponent_infiltrator_keeps_whirlpool_damage_behind_a_substitute() -> Result<()> {
    bypass(Opponent, WHIRLPOOL, ability::INFILTRATOR, true)
}

#[test]
fn opponent_inner_focus_cannot_start_whirlpool_behind_a_substitute() -> Result<()> {
    bypass(Opponent, WHIRLPOOL, ability::INNER_FOCUS, false)
}
