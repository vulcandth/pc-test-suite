use super::*;

fn actual(p: &pc_test_suite::Member) -> [u16; 6] {
    [
        p.max_hp,
        p.attack,
        p.defense,
        p.speed,
        p.sp_attack,
        p.sp_defense,
    ]
}

fn values(dvs: [u8; 6], perfect: bool, expected: [u16; 6]) -> Result<()> {
    let b = Battle::builder(user().dvs(dvs).level(100), foe())
        .perfect_dvs(perfect)
        .start()?;
    assert_eq!(actual(b.player()), expected);
    Ok(())
}

#[test]
fn zero_dvs_give_the_minimum_odd_values() -> Result<()> {
    values([0; 6], false, [311, 206, 206, 206, 206, 206])
}

#[test]
fn perfect_dvs_override_zeros() -> Result<()> {
    values([0; 6], true, [341, 236, 236, 236, 236, 236])
}

#[test]
fn stored_maximum_dvs_give_the_same_maximum() -> Result<()> {
    values([15; 6], false, [341, 236, 236, 236, 236, 236])
}

#[test]
fn the_perfect_option_does_not_exceed_the_maximum() -> Result<()> {
    values([15; 6], true, [341, 236, 236, 236, 236, 236])
}

#[test]
fn six_different_dvs_affect_the_correct_stats() -> Result<()> {
    values([0, 1, 2, 3, 4, 5], false, [311, 208, 210, 212, 214, 216])
}

#[test]
fn the_perfect_option_applies_to_all_six_stats() -> Result<()> {
    values([0, 1, 2, 3, 4, 5], true, [341, 236, 236, 236, 236, 236])
}

fn effort(mode: Effort, evs: [u8; 6], expected: [u16; 6]) -> Result<()> {
    let b = Battle::builder(user().level(100).evs(evs), foe())
        .effort(mode)
        .start()?;
    assert_eq!(actual(b.player()), expected);
    Ok(())
}

#[test]
fn three_points_do_not_raise_attack() -> Result<()> {
    effort(
        Effort::Modern,
        [0, 3, 0, 0, 0, 0],
        [341, 236, 236, 236, 236, 236],
    )
}

#[test]
fn four_points_raise_attack_by_one() -> Result<()> {
    effort(
        Effort::Modern,
        [0, 4, 0, 0, 0, 0],
        [341, 237, 236, 236, 236, 236],
    )
}

#[test]
fn each_effort_value_affects_the_correct_stat() -> Result<()> {
    effort(
        Effort::Modern,
        [4, 8, 12, 16, 20, 24],
        [342, 238, 239, 240, 241, 242],
    )
}

#[test]
fn disabled_effort_values_do_not_affect_any_stat() -> Result<()> {
    effort(
        Effort::Off,
        [4, 8, 12, 16, 20, 24],
        [341, 236, 236, 236, 236, 236],
    )
}

#[test]
fn classic_allows_six_maximum_values() -> Result<()> {
    effort(Effort::Classic, [252; 6], [404, 299, 299, 299, 299, 299])
}

#[test]
fn modern_accepts_510_total() -> Result<()> {
    effort(
        Effort::Modern,
        [252, 252, 6, 0, 0, 0],
        [404, 299, 237, 236, 236, 236],
    )
}

#[test]
fn modern_rejects_511_total() -> Result<()> {
    let b = Battle::builder(user().evs([252, 252, 7, 0, 0, 0]), foe())
        .effort(Effort::Modern)
        .start();
    assert!(format!("{:#}", b.err().expect("511 EVs")).contains("510 total"));
    Ok(())
}

#[test]
fn classic_accepts_511_total() -> Result<()> {
    let b = Battle::builder(user().evs([252, 252, 7, 0, 0, 0]), foe())
        .effort(Effort::Classic)
        .start()?;
    assert_eq!(b.evs(Player, 1)?, [252, 252, 7, 0, 0, 0]);
    Ok(())
}

#[test]
fn classic_can_add_a_point_above_510() -> Result<()> {
    let mut b = Battle::builder(
        mon(MEW, [QUICK_ATTACK]).evs([252, 252, 6, 0, 0, 0]),
        foe().hp(1),
    )
    .effort(Effort::Classic)
    .start()?;
    b.turn(QUICK_ATTACK, SPLASH)?;
    assert_eq!(b.evs(Player, 1)?[3], 1);
    Ok(())
}

#[test]
fn modern_stops_at_510() -> Result<()> {
    let mut b = Battle::builder(
        mon(MEW, [QUICK_ATTACK]).evs([252, 252, 6, 0, 0, 0]),
        foe().hp(1),
    )
    .effort(Effort::Modern)
    .start()?;
    b.turn(QUICK_ATTACK, SPLASH)?;
    assert_eq!(b.evs(Player, 1)?[3], 0);
    Ok(())
}
