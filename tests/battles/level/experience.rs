use super::*;

fn player() -> Mon {
    mon(MEW, [QUICK_ATTACK])
}

fn points(member: Mon, wild: bool, expected: u32) -> Result<()> {
    let builder = Battle::builder(member, target()).evolution(Evolution::AfterBattle);
    let mut b = if wild { builder.wild() } else { builder }.start()?;
    let before = b.experience(Player, 1)?;
    b.turn(QUICK_ATTACK, SPLASH)?;
    assert_eq!(b.experience(Player, 1)? - before, expected);
    Ok(())
}

#[test]
fn a_wild_knockout_gives_the_base_award() -> Result<()> {
    points(player(), true, 14)
}

#[test]
fn a_trainer_knockout_gives_the_bonus() -> Result<()> {
    points(player(), false, 21)
}

#[test]
fn lucky_egg_boosts_the_wild_award() -> Result<()> {
    points(player().item(item::LUCKY_EGG), true, 21)
}

#[test]
fn lucky_egg_also_boosts_the_trainer_award() -> Result<()> {
    points(player().item(item::LUCKY_EGG), false, 31)
}

#[test]
fn level_100_cannot_gain_experience() -> Result<()> {
    points(player().level(100), false, 0)
}

#[test]
fn only_one_point_is_available_at_the_cap() -> Result<()> {
    points(player().level(99).xp_to_next(1), false, 1)
}

#[test]
fn a_former_active_member_gets_experience() -> Result<()> {
    let mut b = trainer([mon(EEVEE, [SPLASH]), player()])?;
    let before = b.experience(Player, 1)?;
    b.turn(switch(2), SPLASH)?;
    b.turn(QUICK_ATTACK, SPLASH)?;
    assert!(b.experience(Player, 1)? > before);
    Ok(())
}

#[test]
fn a_reserve_that_never_entered_gets_no_experience() -> Result<()> {
    let mut b = trainer([player(), mon(EEVEE, [SPLASH])])?;
    let before = b.experience(Player, 2)?;
    b.turn(QUICK_ATTACK, SPLASH)?;
    assert_eq!(b.experience(Player, 2)?, before);
    Ok(())
}

#[test]
fn an_exp_share_holder_receives_half_the_award() -> Result<()> {
    let mut b = trainer([player(), mon(EEVEE, [SPLASH]).item(item::EXP_SHARE)])?;
    let before = b.experience(Player, 2)?;
    b.turn(QUICK_ATTACK, SPLASH)?;
    assert_eq!(b.experience(Player, 2)? - before, 10);
    Ok(())
}

#[test]
fn an_active_holder_does_not_collect_twice() -> Result<()> {
    let mut b = trainer(player().item(item::EXP_SHARE))?;
    let before = b.experience(Player, 1)?;
    b.turn(QUICK_ATTACK, SPLASH)?;
    assert_eq!(b.experience(Player, 1)? - before, 21);
    Ok(())
}

#[test]
fn the_bench_can_learn_a_move() -> Result<()> {
    let mut b = trainer([player(), squirtle(6).item(item::EXP_SHARE)])?;
    b.turn(QUICK_ATTACK, SPLASH)?;
    assert_eq!(b.party(Player, 2)?.moves[1], WATER_GUN);
    Ok(())
}

#[test]
fn the_bench_does_not_change_the_active_moves() -> Result<()> {
    let mut b = trainer([player(), squirtle(6).item(item::EXP_SHARE)])?;
    let t = b.turn(QUICK_ATTACK, SPLASH)?;
    assert_eq!(t.before.player.moves, t.after.player.moves);
    Ok(())
}
