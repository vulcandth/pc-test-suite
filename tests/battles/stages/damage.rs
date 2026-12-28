use super::*;

// Both moves have 80 power and neutral effectiveness. Neither has a same-type bonus.
// At level 50 the two Mew have equal offensive and defensive stats.
// Apply the stage fraction to 22 × 80. Divide by 50, discard the remainder, and add 2.
fn damage(
    attacker: Side,
    movement: Move,
    side: Side,
    stat: Stat,
    stage: i8,
    expected: u16,
) -> Result<()> {
    let team = mon(MEW, [DRAGON_CLAW, POWER_GEM, SPLASH]);
    let mut b = Battle::builder(team.clone(), team.evs([0, 0, 0, 4, 0, 0]))
        .stage(side, stat, stage)
        .start()?;
    let (p, o, target) = match attacker {
        Player => (movement, SPLASH, Opponent),
        Opponent => (SPLASH, movement, Player),
    };
    let t = b.roll_in(24, 23).roll_in(16, 15).turn(p, o)?;
    assert_eq!(t.before.active(side).stage(stat), stage);
    assert_eq!(
        t.before.active(target).hp - t.before_residual.active(target).hp,
        expected
    );
    Ok(())
}

macro_rules! damage_at {
    ($name:ident, $stage:expr, $offense:expr, $defense:expr) => {
        mod $name {
            use super::*;
            #[test]
            fn player_attack() -> Result<()> {
                damage(Player, DRAGON_CLAW, Player, Attack, $stage, $offense)
            }

            #[test]
            fn player_defense() -> Result<()> {
                damage(Opponent, DRAGON_CLAW, Player, Defense, $stage, $defense)
            }

            #[test]
            fn player_special_attack() -> Result<()> {
                damage(Player, POWER_GEM, Player, SpAttack, $stage, $offense)
            }

            #[test]
            fn player_special_defense() -> Result<()> {
                damage(Opponent, POWER_GEM, Player, SpDefense, $stage, $defense)
            }

            #[test]
            fn opponent_attack() -> Result<()> {
                damage(Opponent, DRAGON_CLAW, Opponent, Attack, $stage, $offense)
            }

            #[test]
            fn opponent_defense() -> Result<()> {
                damage(Player, DRAGON_CLAW, Opponent, Defense, $stage, $defense)
            }

            #[test]
            fn opponent_special_attack() -> Result<()> {
                damage(Opponent, POWER_GEM, Opponent, SpAttack, $stage, $offense)
            }

            #[test]
            fn opponent_special_defense() -> Result<()> {
                damage(Player, POWER_GEM, Opponent, SpDefense, $stage, $defense)
            }
        }
    };
}

// The last two values are the HP loss for an offensive stage and a defensive stage.
damage_at!(minus_six, -6, 10, 142);
damage_at!(minus_five, -5, 12, 125);
damage_at!(minus_four, -4, 13, 107);
damage_at!(minus_three, -3, 16, 90);
damage_at!(minus_two, -2, 19, 72);
damage_at!(minus_one, -1, 25, 54);
damage_at!(neutral, 0, 37, 37);
damage_at!(plus_one, 1, 54, 25);
damage_at!(plus_two, 2, 72, 19);
damage_at!(plus_three, 3, 90, 16);
damage_at!(plus_four, 4, 107, 13);
damage_at!(plus_five, 5, 125, 12);
damage_at!(plus_six, 6, 142, 10);

#[test]
fn attack_does_not_boost_a_special_move() -> Result<()> {
    damage(Player, POWER_GEM, Player, Attack, 6, 37)
}

#[test]
fn special_attack_does_not_boost_a_physical_move() -> Result<()> {
    damage(Player, DRAGON_CLAW, Player, SpAttack, 6, 37)
}

#[test]
fn defense_does_not_weaken_a_special_move() -> Result<()> {
    damage(Opponent, POWER_GEM, Player, Defense, 6, 37)
}

#[test]
fn special_defense_does_not_weaken_a_physical_move() -> Result<()> {
    damage(Opponent, DRAGON_CLAW, Player, SpDefense, 6, 37)
}

#[test]
fn the_target_attack_stage_has_no_effect_on_dragon_claw() -> Result<()> {
    damage(Player, DRAGON_CLAW, Opponent, Attack, 6, 37)
}

#[test]
fn the_user_defense_stage_has_no_effect_on_dragon_claw() -> Result<()> {
    damage(Player, DRAGON_CLAW, Player, Defense, -6, 37)
}
