use super::*;

fn attack(side: Side, barrier: Move, defense: Move, miss: bool, kept: bool) -> Result<()> {
    let target = mon(MEW, [barrier, SPLASH, PROTECT, SUBSTITUTE]);
    let user = mon(MILTANK, [SPLASH, BRICK_BREAK])
        .level(30)
        .ability(ability::THICK_FAT);
    let mut b = builder(side, target, user)
        .stage(side.other(), Accuracy, -6)
        .start()?;
    let first = play(&mut b, side, barrier, SPLASH)?;
    assert_eq!(turns(first.after.active(side), barrier), 4);
    if defense != PROTECT {
        b.accuracy_roll(side.other(), if miss { 99 } else { 0 });
    }
    let t = play(&mut b, side, defense, BRICK_BREAK)?;
    if miss || defense == PROTECT {
        assert!(t.hits.is_empty());
    } else {
        assert_eq!(t.hits[0].hit_substitute, defense == SUBSTITUTE);
    }
    assert_eq!(
        turns(t.after.active(side), barrier),
        if kept { 3 } else { 0 }
    );
    Ok(())
}

fn ghost(side: Side, barrier: Move, ability: Ability, kept: bool) -> Result<()> {
    let user = mon(MILTANK, [SPLASH, BRICK_BREAK])
        .level(30)
        .ability(ability);
    let mut b = battle(side, mon(GASTLY, [barrier, SPLASH]), user)?;
    play(&mut b, side, barrier, SPLASH)?;
    let t = play(&mut b, side, SPLASH, BRICK_BREAK)?;
    assert_eq!(t.hits.len(), usize::from(ability == ability::SCRAPPY));
    assert_eq!(
        turns(t.after.active(side), barrier),
        if kept { 3 } else { 0 }
    );
    Ok(())
}

fn both(side: Side, action: Move, check_target: bool) -> Result<()> {
    let target = mon(MEW, [REFLECT, LIGHT_SCREEN, SPLASH]);
    let other = mon(MILTANK, [REFLECT, LIGHT_SCREEN, TACKLE, BRICK_BREAK]);
    let mut b = battle(side, target, other)?;
    play(&mut b, side, REFLECT, LIGHT_SCREEN)?;
    play(&mut b, side, LIGHT_SCREEN, REFLECT)?;
    let t = play(&mut b, side, SPLASH, action)?;
    let member = t
        .after
        .active(if check_target { side } else { side.other() });
    let expected = match (action, check_target) {
        (BRICK_BREAK, true) => (0, 0),
        (_, true) => (2, 3),
        (_, false) => (3, 2),
    };
    assert_eq!((member.reflect, member.light_screen), expected);
    Ok(())
}

#[test]
fn player_brick_break_removes_reflect_on_a_hit() -> Result<()> {
    attack(Player, REFLECT, SPLASH, false, false)
}

#[test]
fn player_a_miss_preserves_reflect() -> Result<()> {
    attack(Player, REFLECT, SPLASH, true, true)
}

#[test]
fn player_protect_preserves_reflect() -> Result<()> {
    attack(Player, REFLECT, PROTECT, false, true)
}

#[test]
fn player_an_immune_ghost_keeps_reflect() -> Result<()> {
    ghost(Player, REFLECT, ability::THICK_FAT, true)
}

#[test]
fn player_scrappy_breaks_reflect_on_a_ghost() -> Result<()> {
    ghost(Player, REFLECT, ability::SCRAPPY, false)
}

#[test]
fn player_a_hit_on_a_substitute_removes_reflect() -> Result<()> {
    attack(Player, REFLECT, SUBSTITUTE, false, false)
}

#[test]
fn player_brick_break_removes_light_screen_on_a_hit() -> Result<()> {
    attack(Player, LIGHT_SCREEN, SPLASH, false, false)
}

#[test]
fn player_a_miss_preserves_light_screen() -> Result<()> {
    attack(Player, LIGHT_SCREEN, SPLASH, true, true)
}

#[test]
fn player_protect_preserves_light_screen() -> Result<()> {
    attack(Player, LIGHT_SCREEN, PROTECT, false, true)
}

#[test]
fn player_an_immune_ghost_keeps_light_screen() -> Result<()> {
    ghost(Player, LIGHT_SCREEN, ability::THICK_FAT, true)
}

#[test]
fn player_scrappy_breaks_light_screen_on_a_ghost() -> Result<()> {
    ghost(Player, LIGHT_SCREEN, ability::SCRAPPY, false)
}

#[test]
fn player_a_hit_on_a_substitute_removes_light_screen() -> Result<()> {
    attack(Player, LIGHT_SCREEN, SUBSTITUTE, false, false)
}

#[test]
fn player_brick_break_keeps_safeguard_on_a_hit() -> Result<()> {
    attack(Player, SAFEGUARD, SPLASH, false, true)
}

#[test]
fn player_a_miss_preserves_safeguard() -> Result<()> {
    attack(Player, SAFEGUARD, SPLASH, true, true)
}

#[test]
fn player_protect_preserves_safeguard() -> Result<()> {
    attack(Player, SAFEGUARD, PROTECT, false, true)
}

#[test]
fn player_an_immune_ghost_keeps_safeguard() -> Result<()> {
    ghost(Player, SAFEGUARD, ability::THICK_FAT, true)
}

#[test]
fn player_scrappy_leaves_safeguard_on_a_ghost() -> Result<()> {
    ghost(Player, SAFEGUARD, ability::SCRAPPY, true)
}

#[test]
fn player_a_hit_on_a_substitute_keeps_safeguard() -> Result<()> {
    attack(Player, SAFEGUARD, SUBSTITUTE, false, true)
}

#[test]
fn player_brick_break_removes_both_target_screens() -> Result<()> {
    both(Player, BRICK_BREAK, true)
}

#[test]
fn player_brick_break_keeps_both_attacker_screens() -> Result<()> {
    both(Player, BRICK_BREAK, false)
}

#[test]
fn player_tackle_keeps_both_target_screens() -> Result<()> {
    both(Player, TACKLE, true)
}

#[test]
fn player_tackle_keeps_both_attacker_screens() -> Result<()> {
    both(Player, TACKLE, false)
}

#[test]
fn opponent_brick_break_removes_reflect_on_a_hit() -> Result<()> {
    attack(Opponent, REFLECT, SPLASH, false, false)
}

#[test]
fn opponent_a_miss_preserves_reflect() -> Result<()> {
    attack(Opponent, REFLECT, SPLASH, true, true)
}

#[test]
fn opponent_protect_preserves_reflect() -> Result<()> {
    attack(Opponent, REFLECT, PROTECT, false, true)
}

#[test]
fn opponent_an_immune_ghost_keeps_reflect() -> Result<()> {
    ghost(Opponent, REFLECT, ability::THICK_FAT, true)
}

#[test]
fn opponent_scrappy_breaks_reflect_on_a_ghost() -> Result<()> {
    ghost(Opponent, REFLECT, ability::SCRAPPY, false)
}

#[test]
fn opponent_a_hit_on_a_substitute_removes_reflect() -> Result<()> {
    attack(Opponent, REFLECT, SUBSTITUTE, false, false)
}

#[test]
fn opponent_brick_break_removes_light_screen_on_a_hit() -> Result<()> {
    attack(Opponent, LIGHT_SCREEN, SPLASH, false, false)
}

#[test]
fn opponent_a_miss_preserves_light_screen() -> Result<()> {
    attack(Opponent, LIGHT_SCREEN, SPLASH, true, true)
}

#[test]
fn opponent_protect_preserves_light_screen() -> Result<()> {
    attack(Opponent, LIGHT_SCREEN, PROTECT, false, true)
}

#[test]
fn opponent_an_immune_ghost_keeps_light_screen() -> Result<()> {
    ghost(Opponent, LIGHT_SCREEN, ability::THICK_FAT, true)
}

#[test]
fn opponent_scrappy_breaks_light_screen_on_a_ghost() -> Result<()> {
    ghost(Opponent, LIGHT_SCREEN, ability::SCRAPPY, false)
}

#[test]
fn opponent_a_hit_on_a_substitute_removes_light_screen() -> Result<()> {
    attack(Opponent, LIGHT_SCREEN, SUBSTITUTE, false, false)
}

#[test]
fn opponent_brick_break_keeps_safeguard_on_a_hit() -> Result<()> {
    attack(Opponent, SAFEGUARD, SPLASH, false, true)
}

#[test]
fn opponent_a_miss_preserves_safeguard() -> Result<()> {
    attack(Opponent, SAFEGUARD, SPLASH, true, true)
}

#[test]
fn opponent_protect_preserves_safeguard() -> Result<()> {
    attack(Opponent, SAFEGUARD, PROTECT, false, true)
}

#[test]
fn opponent_an_immune_ghost_keeps_safeguard() -> Result<()> {
    ghost(Opponent, SAFEGUARD, ability::THICK_FAT, true)
}

#[test]
fn opponent_scrappy_leaves_safeguard_on_a_ghost() -> Result<()> {
    ghost(Opponent, SAFEGUARD, ability::SCRAPPY, true)
}

#[test]
fn opponent_a_hit_on_a_substitute_keeps_safeguard() -> Result<()> {
    attack(Opponent, SAFEGUARD, SUBSTITUTE, false, true)
}

#[test]
fn opponent_brick_break_removes_both_target_screens() -> Result<()> {
    both(Opponent, BRICK_BREAK, true)
}

#[test]
fn opponent_brick_break_keeps_both_attacker_screens() -> Result<()> {
    both(Opponent, BRICK_BREAK, false)
}

#[test]
fn opponent_tackle_keeps_both_target_screens() -> Result<()> {
    both(Opponent, TACKLE, true)
}

#[test]
fn opponent_tackle_keeps_both_attacker_screens() -> Result<()> {
    both(Opponent, TACKLE, false)
}
