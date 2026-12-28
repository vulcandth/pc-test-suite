use super::*;
use ability::{INFILTRATOR, INNER_FOCUS};

fn sample(
    side: Side,
    barrier: Move,
    attack: Move,
    ability: Ability,
    split: bool,
    setup: Move,
) -> Result<(Battle, u16)> {
    let owner = mon(EEVEE, [SPLASH, barrier]).ability(ability::ADAPTABILITY);
    let other = mon(CROBAT, [SPLASH, attack]).level(40).ability(ability);
    let mut b = builder(side, owner, other).move_split(split).start()?;
    play(&mut b, side, setup, SPLASH)?;
    b.roll_in(24, 23).roll_in(16, 15);
    let t = play(&mut b, side, SPLASH, attack)?;
    let hit = t.hits[0];
    assert_eq!(hit.target, side);
    assert!(hit.hp_after > 0 && hit.damage() > 0);
    assert_eq!(
        turns(t.after.active(side), barrier),
        if setup == barrier { 3 } else { 0 }
    );
    Ok((b, hit.damage()))
}

fn reduction(
    side: Side,
    barrier: Move,
    attack: Move,
    ability: Ability,
    split: bool,
    reduced: bool,
) -> Result<()> {
    let (_control, full) = sample(side, barrier, attack, ability, split, SPLASH)?;
    let (_b, actual) = sample(side, barrier, attack, ability, split, barrier)?;
    // The game doubles Defense before it adds 2 HP to the base damage.
    let expected = if reduced { (full - 2) / 2 + 2 } else { full };
    assert_eq!(actual, expected);
    Ok(())
}

fn fixed(side: Side, screen: Move, attack: Move, value: u16) -> Result<()> {
    let user = mon(MEW, [screen, SPLASH]);
    let mut b = battle(side, user, mon(SNORLAX, [SPLASH, attack]).level(35))?;
    play(&mut b, side, screen, SPLASH)?;
    let t = play(&mut b, side, SPLASH, attack)?;
    assert_eq!(t.hits[0].damage(), value);
    Ok(())
}

#[test]
fn player_reflect_reduces_tackle() -> Result<()> {
    reduction(Player, REFLECT, TACKLE, INNER_FOCUS, true, true)
}

#[test]
fn player_light_screen_leaves_full_damage_from_tackle() -> Result<()> {
    reduction(Player, LIGHT_SCREEN, TACKLE, INNER_FOCUS, true, false)
}

#[test]
fn player_infiltrator_bypasses_reflect_with_tackle() -> Result<()> {
    reduction(Player, REFLECT, TACKLE, INFILTRATOR, true, false)
}

#[test]
fn player_reflect_leaves_full_damage_from_water_gun() -> Result<()> {
    reduction(Player, REFLECT, WATER_GUN, INNER_FOCUS, true, false)
}

#[test]
fn player_light_screen_reduces_water_gun() -> Result<()> {
    reduction(Player, LIGHT_SCREEN, WATER_GUN, INNER_FOCUS, true, true)
}

#[test]
fn player_infiltrator_bypasses_light_screen_with_water_gun() -> Result<()> {
    reduction(Player, LIGHT_SCREEN, WATER_GUN, INFILTRATOR, true, false)
}

#[test]
fn player_reflect_leaves_full_damage_from_psystrike() -> Result<()> {
    reduction(Player, REFLECT, PSYSTRIKE, INNER_FOCUS, true, false)
}

#[test]
fn player_light_screen_reduces_psystrike() -> Result<()> {
    reduction(Player, LIGHT_SCREEN, PSYSTRIKE, INNER_FOCUS, true, true)
}

#[test]
fn player_infiltrator_bypasses_light_screen_with_psystrike() -> Result<()> {
    reduction(Player, LIGHT_SCREEN, PSYSTRIKE, INFILTRATOR, true, false)
}

#[test]
fn player_reflect_reduces_fire_punch_with_the_split() -> Result<()> {
    reduction(Player, REFLECT, FIRE_PUNCH, INNER_FOCUS, true, true)
}

#[test]
fn player_light_screen_leaves_full_damage_from_fire_punch_with_the_split() -> Result<()> {
    reduction(Player, LIGHT_SCREEN, FIRE_PUNCH, INNER_FOCUS, true, false)
}

#[test]
fn player_reflect_leaves_full_damage_from_fire_punch_by_type() -> Result<()> {
    reduction(Player, REFLECT, FIRE_PUNCH, INNER_FOCUS, false, false)
}

#[test]
fn player_light_screen_reduces_fire_punch_by_type() -> Result<()> {
    reduction(Player, LIGHT_SCREEN, FIRE_PUNCH, INNER_FOCUS, false, true)
}

#[test]
fn player_reflect_leaves_full_damage_from_swift_with_the_split() -> Result<()> {
    reduction(Player, REFLECT, SWIFT, INNER_FOCUS, true, false)
}

#[test]
fn player_light_screen_reduces_swift_with_the_split() -> Result<()> {
    reduction(Player, LIGHT_SCREEN, SWIFT, INNER_FOCUS, true, true)
}

#[test]
fn player_reflect_reduces_swift_by_type() -> Result<()> {
    reduction(Player, REFLECT, SWIFT, INNER_FOCUS, false, true)
}

#[test]
fn player_light_screen_leaves_full_damage_from_swift_by_type() -> Result<()> {
    reduction(Player, LIGHT_SCREEN, SWIFT, INNER_FOCUS, false, false)
}

#[test]
fn player_reflect_reduces_bite_with_the_split() -> Result<()> {
    reduction(Player, REFLECT, BITE, INNER_FOCUS, true, true)
}

#[test]
fn player_light_screen_leaves_full_damage_from_bite_with_the_split() -> Result<()> {
    reduction(Player, LIGHT_SCREEN, BITE, INNER_FOCUS, true, false)
}

#[test]
fn player_reflect_leaves_full_damage_from_bite_by_type() -> Result<()> {
    reduction(Player, REFLECT, BITE, INNER_FOCUS, false, false)
}

#[test]
fn player_light_screen_reduces_bite_by_type() -> Result<()> {
    reduction(Player, LIGHT_SCREEN, BITE, INNER_FOCUS, false, true)
}

#[test]
fn player_reflect_does_not_reduce_seismic_toss() -> Result<()> {
    fixed(Player, REFLECT, SEISMIC_TOSS, 35)
}

#[test]
fn player_light_screen_does_not_reduce_seismic_toss() -> Result<()> {
    fixed(Player, LIGHT_SCREEN, SEISMIC_TOSS, 35)
}

#[test]
fn player_light_screen_does_not_reduce_dragon_rage() -> Result<()> {
    fixed(Player, LIGHT_SCREEN, DRAGON_RAGE, 40)
}

#[test]
fn player_reflect_does_not_reduce_dragon_rage() -> Result<()> {
    fixed(Player, REFLECT, DRAGON_RAGE, 40)
}

#[test]
fn opponent_reflect_reduces_tackle() -> Result<()> {
    reduction(Opponent, REFLECT, TACKLE, INNER_FOCUS, true, true)
}

#[test]
fn opponent_light_screen_leaves_full_damage_from_tackle() -> Result<()> {
    reduction(Opponent, LIGHT_SCREEN, TACKLE, INNER_FOCUS, true, false)
}

#[test]
fn opponent_infiltrator_bypasses_reflect_with_tackle() -> Result<()> {
    reduction(Opponent, REFLECT, TACKLE, INFILTRATOR, true, false)
}

#[test]
fn opponent_reflect_leaves_full_damage_from_water_gun() -> Result<()> {
    reduction(Opponent, REFLECT, WATER_GUN, INNER_FOCUS, true, false)
}

#[test]
fn opponent_light_screen_reduces_water_gun() -> Result<()> {
    reduction(Opponent, LIGHT_SCREEN, WATER_GUN, INNER_FOCUS, true, true)
}

#[test]
fn opponent_infiltrator_bypasses_light_screen_with_water_gun() -> Result<()> {
    reduction(Opponent, LIGHT_SCREEN, WATER_GUN, INFILTRATOR, true, false)
}

#[test]
fn opponent_reflect_leaves_full_damage_from_psystrike() -> Result<()> {
    reduction(Opponent, REFLECT, PSYSTRIKE, INNER_FOCUS, true, false)
}

#[test]
fn opponent_light_screen_reduces_psystrike() -> Result<()> {
    reduction(Opponent, LIGHT_SCREEN, PSYSTRIKE, INNER_FOCUS, true, true)
}

#[test]
fn opponent_infiltrator_bypasses_light_screen_with_psystrike() -> Result<()> {
    reduction(Opponent, LIGHT_SCREEN, PSYSTRIKE, INFILTRATOR, true, false)
}

#[test]
fn opponent_reflect_reduces_fire_punch_with_the_split() -> Result<()> {
    reduction(Opponent, REFLECT, FIRE_PUNCH, INNER_FOCUS, true, true)
}

#[test]
fn opponent_light_screen_leaves_full_damage_from_fire_punch_with_the_split() -> Result<()> {
    reduction(Opponent, LIGHT_SCREEN, FIRE_PUNCH, INNER_FOCUS, true, false)
}

#[test]
fn opponent_reflect_leaves_full_damage_from_fire_punch_by_type() -> Result<()> {
    reduction(Opponent, REFLECT, FIRE_PUNCH, INNER_FOCUS, false, false)
}

#[test]
fn opponent_light_screen_reduces_fire_punch_by_type() -> Result<()> {
    reduction(Opponent, LIGHT_SCREEN, FIRE_PUNCH, INNER_FOCUS, false, true)
}

#[test]
fn opponent_reflect_leaves_full_damage_from_swift_with_the_split() -> Result<()> {
    reduction(Opponent, REFLECT, SWIFT, INNER_FOCUS, true, false)
}

#[test]
fn opponent_light_screen_reduces_swift_with_the_split() -> Result<()> {
    reduction(Opponent, LIGHT_SCREEN, SWIFT, INNER_FOCUS, true, true)
}

#[test]
fn opponent_reflect_reduces_swift_by_type() -> Result<()> {
    reduction(Opponent, REFLECT, SWIFT, INNER_FOCUS, false, true)
}

#[test]
fn opponent_light_screen_leaves_full_damage_from_swift_by_type() -> Result<()> {
    reduction(Opponent, LIGHT_SCREEN, SWIFT, INNER_FOCUS, false, false)
}

#[test]
fn opponent_reflect_reduces_bite_with_the_split() -> Result<()> {
    reduction(Opponent, REFLECT, BITE, INNER_FOCUS, true, true)
}

#[test]
fn opponent_light_screen_leaves_full_damage_from_bite_with_the_split() -> Result<()> {
    reduction(Opponent, LIGHT_SCREEN, BITE, INNER_FOCUS, true, false)
}

#[test]
fn opponent_reflect_leaves_full_damage_from_bite_by_type() -> Result<()> {
    reduction(Opponent, REFLECT, BITE, INNER_FOCUS, false, false)
}

#[test]
fn opponent_light_screen_reduces_bite_by_type() -> Result<()> {
    reduction(Opponent, LIGHT_SCREEN, BITE, INNER_FOCUS, false, true)
}

#[test]
fn opponent_reflect_does_not_reduce_seismic_toss() -> Result<()> {
    fixed(Opponent, REFLECT, SEISMIC_TOSS, 35)
}

#[test]
fn opponent_light_screen_does_not_reduce_seismic_toss() -> Result<()> {
    fixed(Opponent, LIGHT_SCREEN, SEISMIC_TOSS, 35)
}

#[test]
fn opponent_light_screen_does_not_reduce_dragon_rage() -> Result<()> {
    fixed(Opponent, LIGHT_SCREEN, DRAGON_RAGE, 40)
}

#[test]
fn opponent_reflect_does_not_reduce_dragon_rage() -> Result<()> {
    fixed(Opponent, REFLECT, DRAGON_RAGE, 40)
}
