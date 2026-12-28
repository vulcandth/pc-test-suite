use super::*;

fn two_sides(
    player: Species,
    opponent: Species,
    first: Side,
    p: u8,
    o: u8,
    player_defense: i8,
    enemy_defense: i8,
) -> Result<()> {
    let mut b = Battle::new(mon(player, [SCREECH]), mon(opponent, [SCREECH]))?;
    let t = b
        .accuracy_roll(Player, p)
        .accuracy_roll(Opponent, o)
        .turn(SCREECH, SCREECH)?;
    let a = AccuracyCheck {
        user: Player,
        movement: SCREECH,
        limit: 85,
        roll: p,
    };
    let z = AccuracyCheck {
        user: Opponent,
        roll: o,
        ..a
    };
    assert_eq!(
        t.accuracy_checks,
        if first == Player { [a, z] } else { [z, a] }
    );
    assert_eq!(b.player().stage(Defense), player_defense);
    assert_eq!(b.opponent().stage(Defense), enemy_defense);
    Ok(())
}

#[test]
fn faster_player_hits_and_opponent_misses() -> Result<()> {
    two_sides(MEW, SNORLAX, Player, 84, 85, 0, -2)
}

#[test]
fn slower_player_hits_and_opponent_misses() -> Result<()> {
    two_sides(SNORLAX, MEW, Opponent, 84, 85, 0, -2)
}

#[test]
fn faster_opponent_hits_and_player_misses() -> Result<()> {
    two_sides(SNORLAX, MEW, Opponent, 85, 84, -2, 0)
}

#[test]
fn slower_opponent_hits_and_player_misses() -> Result<()> {
    two_sides(MEW, SNORLAX, Player, 85, 84, -2, 0)
}

fn ember(roll: u8, status: Status) -> Result<()> {
    let mut b = Battle::new(mon(MEW, [EMBER]), mon(SNORLAX, [SPLASH]))?;
    let t = b
        .roll_in(100, roll)
        .accuracy_roll(Player, 99)
        .turn(EMBER, SPLASH)?;
    assert_eq!(
        t.accuracy_checks,
        [AccuracyCheck {
            user: Player,
            movement: EMBER,
            limit: 100,
            roll: 99
        }]
    );
    assert_eq!(b.opponent().status, status);
    Ok(())
}

#[test]
fn a_hit_on_99_can_burn_on_9() -> Result<()> {
    ember(9, Status::Burn)
}

#[test]
fn a_hit_on_99_does_not_burn_on_10() -> Result<()> {
    ember(10, Status::Healthy)
}

fn raw(bytes: impl IntoIterator<Item = u8>, roll: u8, stage: i8) -> Result<()> {
    let mut b = Battle::new(mon(MEW, [SCREECH]), mon(SNORLAX, [SPLASH]))?;
    let t = b.rolls(bytes).turn(SCREECH, SPLASH)?;
    assert_eq!(
        t.accuracy_checks,
        [AccuracyCheck {
            user: Player,
            movement: SCREECH,
            limit: 85,
            roll
        }]
    );
    assert_eq!(b.opponent().stage(Defense), stage);
    Ok(())
}

#[test]
fn byte_199_is_the_last_accepted_value() -> Result<()> {
    raw([199], 99, 0)
}

#[test]
fn byte_200_requires_another_byte() -> Result<()> {
    raw([200, 184], 84, -2)
}

#[test]
fn multiple_rejections_produce_only_one_accuracy_check() -> Result<()> {
    raw([255, 200, 185], 85, 0)
}

#[test]
fn zero_needs_no_other_byte() -> Result<()> {
    raw([0], 0, -2)
}

#[test]
fn a_natural_accuracy_check_can_be_replayed() -> Result<()> {
    let setup = Battle::builder(mon(MEW, [SPLASH]), mon(SNORLAX, [THUNDER_WAVE]));
    let mut b = setup.clone().start()?;
    let first = b.turn(SPLASH, THUNDER_WAVE)?;
    let roll = first.accuracy_checks[0].roll;
    assert!(roll < 100);
    let mut replay = setup.seed(1234).start()?;
    let next = replay
        .accuracy_roll(Opponent, roll)
        .turn(SPLASH, THUNDER_WAVE)?;
    assert_eq!(first.accuracy_checks, next.accuracy_checks);
    assert_eq!(first.after.player.status, next.after.player.status);
    Ok(())
}

#[test]
fn a_range_override_can_still_set_the_other_sides_accuracy() -> Result<()> {
    let mut b = Battle::new(mon(MEW, [SCREECH]), mon(SNORLAX, [SCREECH]))?;
    let t = b
        .roll_in(100, 84)
        .accuracy_roll(Player, 85)
        .turn(SCREECH, SCREECH)?;
    assert_eq!(t.accuracy_checks[1].roll, 84);
    assert_eq!(b.player().stage(Defense), -2);
    assert_eq!(b.opponent().stage(Defense), 0);
    Ok(())
}
