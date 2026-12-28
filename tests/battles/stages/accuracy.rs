use super::*;

// Zap Cannon has 50 accuracy. Subtract the target's evasion stage from the user's accuracy stage.
// Use the Generation V fractions. The game discards the remainder before the roll.
fn check(side: Side, accuracy: i8, evasion: i8, roll: u8, hit: bool) -> Result<()> {
    let attacker = mon(MEW, [ZAP_CANNON]);
    let (setup, p, o, target) = match side {
        Player => (
            Battle::builder(attacker, foe()),
            ZAP_CANNON,
            SPLASH,
            Opponent,
        ),
        Opponent => (Battle::builder(foe(), attacker), SPLASH, ZAP_CANNON, Player),
    };
    let mut b = setup
        .stage(side, Accuracy, accuracy)
        .stage(target, Evasion, evasion)
        .start()?;
    let t = b.roll_in(100, roll).turn(p, o)?;
    assert_eq!(
        t.after_first.active(target).hp < t.before.active(target).hp,
        hit
    );
    Ok(())
}

macro_rules! boundary {
    ($name:ident,$stage:expr,$limit:expr) => {
        mod $name {
            use super::*;
            #[test]
            fn player_accuracy_last_hit() -> Result<()> {
                check(Player, $stage, 0, $limit - 1, true)
            }

            #[test]
            fn player_accuracy_first_miss() -> Result<()> {
                check(Player, $stage, 0, $limit, false)
            }

            #[test]
            fn opponent_accuracy_last_hit() -> Result<()> {
                check(Opponent, $stage, 0, $limit - 1, true)
            }

            #[test]
            fn opponent_accuracy_first_miss() -> Result<()> {
                check(Opponent, $stage, 0, $limit, false)
            }

            #[test]
            fn player_evasion_last_hit() -> Result<()> {
                check(Opponent, 0, -$stage, $limit - 1, true)
            }

            #[test]
            fn player_evasion_first_miss() -> Result<()> {
                check(Opponent, 0, -$stage, $limit, false)
            }

            #[test]
            fn opponent_evasion_last_hit() -> Result<()> {
                check(Player, 0, -$stage, $limit - 1, true)
            }

            #[test]
            fn opponent_evasion_first_miss() -> Result<()> {
                check(Player, 0, -$stage, $limit, false)
            }
        }
    };
}

// The module name gives the combined stage.
boundary!(minus_six, -6, 16);
boundary!(minus_five, -5, 18);
boundary!(minus_four, -4, 21);
boundary!(minus_three, -3, 25);
boundary!(minus_two, -2, 30);
boundary!(minus_one, -1, 37);
boundary!(neutral, 0, 50);
boundary!(plus_one, 1, 66);
boundary!(plus_two, 2, 83);

macro_rules! full_accuracy {
    ($name:ident,$stage:expr) => {
        mod $name {
            use super::*;
            #[test]
            fn the_highest_roll_hits_after_an_accuracy_boost() -> Result<()> {
                check(Player, $stage, 0, 99, true)
            }
            #[test]
            fn the_highest_roll_hits_after_an_evasion_drop() -> Result<()> {
                check(Opponent, 0, -$stage, 99, true)
            }
        }
    };
}

full_accuracy!(plus_three, 3);
full_accuracy!(plus_four, 4);
full_accuracy!(plus_five, 5);
full_accuracy!(plus_six, 6);

#[test]
fn two_maximum_boosts_cancel_on_the_last_hit() -> Result<()> {
    check(Player, 6, 6, 49, true)
}

#[test]
fn two_maximum_boosts_cancel_on_the_first_miss() -> Result<()> {
    check(Player, 6, 6, 50, false)
}

#[test]
fn two_maximum_drops_cancel_on_the_last_hit() -> Result<()> {
    check(Opponent, -6, -6, 49, true)
}

#[test]
fn two_maximum_drops_cancel_on_the_first_miss() -> Result<()> {
    check(Opponent, -6, -6, 50, false)
}

#[test]
fn the_combined_stage_has_a_lower_limit_on_the_last_hit() -> Result<()> {
    check(Player, -6, 6, 15, true)
}

#[test]
fn the_combined_stage_has_a_lower_limit_on_the_first_miss() -> Result<()> {
    check(Player, -6, 6, 16, false)
}

#[test]
fn two_three_stage_changes_reach_the_last_hit_at_minus_six() -> Result<()> {
    check(Player, -3, 3, 15, true)
}

#[test]
fn two_three_stage_changes_reach_the_first_miss_at_minus_six() -> Result<()> {
    check(Player, -3, 3, 16, false)
}

#[test]
fn a_small_positive_difference_increases_the_last_hit() -> Result<()> {
    check(Opponent, 5, 4, 65, true)
}

#[test]
fn a_small_positive_difference_increases_the_first_miss() -> Result<()> {
    check(Opponent, 5, 4, 66, false)
}

#[test]
fn a_small_negative_difference_decreases_the_last_hit() -> Result<()> {
    check(Player, -5, -4, 36, true)
}

#[test]
fn a_small_negative_difference_decreases_the_first_miss() -> Result<()> {
    check(Player, -5, -4, 37, false)
}

#[test]
fn the_highest_roll_misses_one_stage_below_full_accuracy() -> Result<()> {
    check(Player, 2, 0, 99, false)
}

#[test]
fn an_evasion_drop_of_two_can_still_allow_a_miss() -> Result<()> {
    check(Opponent, 0, -2, 99, false)
}
