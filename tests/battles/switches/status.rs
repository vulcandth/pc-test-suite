use super::*;

fn on_entry(side: Side, original: Status, change: Action, next: Status) -> Result<(Battle, Turn)> {
    let team = [
        mon(MEW, [SPLASH, BATON_PASS]).status(original),
        mon(MAGIKARP, [SPLASH]).status(next),
    ];
    let mut b = battle(side, team, mon(SNORLAX, [SPLASH]))?;
    play(&mut b, side, SPLASH, SPLASH)?;
    let t = play(&mut b, side, change, SPLASH)?;
    assert_eq!(t.after.active(side).slot, 2);
    assert_eq!(b.party(side, 1)?.status, original);
    assert_eq!(t.after.active(side).status, next);
    Ok((b, t))
}

fn health(side: Side, original: Status, next: Status, divisor: u16) -> Result<()> {
    let (_b, t) = on_entry(side, original, BATON_PASS.into(), next)?;
    let reserve = t.after.active(side);
    let damage = reserve.max_hp.checked_div(divisor).unwrap_or(0);
    assert_eq!(reserve.max_hp - reserve.hp, damage);
    Ok(())
}

fn toxic(side: Side, original: Status, change: Action, count_only: bool) -> Result<()> {
    let (_b, t) = on_entry(side, original, change, Status::Toxic)?;
    let reserve = t.after.active(side);
    if count_only {
        assert_eq!(reserve.toxic_count, 1);
    } else {
        assert_eq!(reserve.max_hp - reserve.hp, reserve.max_hp / 16);
    }
    Ok(())
}

#[test]
fn player_burn_stays_on_the_bench() -> Result<()> {
    health(Player, Status::Burn, Status::Healthy, 0)
}

#[test]
fn player_the_reserves_burn_causes_damage() -> Result<()> {
    health(Player, Status::Healthy, Status::Burn, 16)
}

#[test]
fn player_poison_stays_on_the_bench() -> Result<()> {
    health(Player, Status::Poison, Status::Healthy, 0)
}

#[test]
fn player_the_reserves_poison_causes_damage() -> Result<()> {
    health(Player, Status::Healthy, Status::Poison, 8)
}

#[test]
fn player_bad_poison_stays_on_the_bench() -> Result<()> {
    health(Player, Status::Toxic, Status::Healthy, 0)
}

#[test]
fn player_a_sleeping_reserve_keeps_its_sleep_count() -> Result<()> {
    health(Player, Status::Healthy, Status::Sleep(3), 0)
}

#[test]
#[ignore = "Baton Pass keeps the previous bad poison count. See docs/regressions.md."]
fn player_baton_pass_starts_a_new_toxic_count() -> Result<()> {
    toxic(Player, Status::Toxic, BATON_PASS.into(), true)
}

#[test]
fn player_baton_pass_starts_at_one_without_prior_poison() -> Result<()> {
    toxic(Player, Status::Healthy, BATON_PASS.into(), true)
}

#[test]
fn player_a_normal_switch_starts_a_new_toxic_count() -> Result<()> {
    toxic(Player, Status::Toxic, switch(2), true)
}

#[test]
#[ignore = "Baton Pass keeps the previous bad poison count. See docs/regressions.md."]
fn player_baton_pass_starts_at_one_sixteenth_after_poison() -> Result<()> {
    toxic(Player, Status::Toxic, BATON_PASS.into(), false)
}

#[test]
fn player_baton_pass_starts_at_one_sixteenth_after_a_healthy_lead() -> Result<()> {
    toxic(Player, Status::Healthy, BATON_PASS.into(), false)
}

#[test]
fn player_a_normal_switch_starts_at_one_sixteenth_after_poison() -> Result<()> {
    toxic(Player, Status::Toxic, switch(2), false)
}

#[test]
fn opponent_burn_stays_on_the_bench() -> Result<()> {
    health(Opponent, Status::Burn, Status::Healthy, 0)
}

#[test]
fn opponent_the_reserves_burn_causes_damage() -> Result<()> {
    health(Opponent, Status::Healthy, Status::Burn, 16)
}

#[test]
fn opponent_poison_stays_on_the_bench() -> Result<()> {
    health(Opponent, Status::Poison, Status::Healthy, 0)
}

#[test]
fn opponent_the_reserves_poison_causes_damage() -> Result<()> {
    health(Opponent, Status::Healthy, Status::Poison, 8)
}

#[test]
fn opponent_bad_poison_stays_on_the_bench() -> Result<()> {
    health(Opponent, Status::Toxic, Status::Healthy, 0)
}

#[test]
fn opponent_a_sleeping_reserve_keeps_its_sleep_count() -> Result<()> {
    health(Opponent, Status::Healthy, Status::Sleep(3), 0)
}

#[test]
#[ignore = "Baton Pass keeps the previous bad poison count. See docs/regressions.md."]
fn opponent_baton_pass_starts_a_new_toxic_count() -> Result<()> {
    toxic(Opponent, Status::Toxic, BATON_PASS.into(), true)
}

#[test]
fn opponent_baton_pass_starts_at_one_without_prior_poison() -> Result<()> {
    toxic(Opponent, Status::Healthy, BATON_PASS.into(), true)
}

#[test]
fn opponent_a_normal_switch_starts_a_new_toxic_count() -> Result<()> {
    toxic(Opponent, Status::Toxic, switch(2), true)
}

#[test]
#[ignore = "Baton Pass keeps the previous bad poison count. See docs/regressions.md."]
fn opponent_baton_pass_starts_at_one_sixteenth_after_poison() -> Result<()> {
    toxic(Opponent, Status::Toxic, BATON_PASS.into(), false)
}

#[test]
fn opponent_baton_pass_starts_at_one_sixteenth_after_a_healthy_lead() -> Result<()> {
    toxic(Opponent, Status::Healthy, BATON_PASS.into(), false)
}

#[test]
fn opponent_a_normal_switch_starts_at_one_sixteenth_after_poison() -> Result<()> {
    toxic(Opponent, Status::Toxic, switch(2), false)
}
