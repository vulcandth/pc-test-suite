use pc_test_suite::prelude::*;

// Snorlax is slower in every pair. The game can reverse this order for a higher priority.
fn compare((slow, a): (Move, i8), (fast, b): (Move, i8), first: Side) -> Result<()> {
    let mut battle = Battle::new(
        mon(SNORLAX, [slow]),
        mon(JOLTEON, [fast]).ability(ability::VOLT_ABSORB),
    )?;
    assert!(battle.player().speed < battle.opponent().speed);
    let t = battle.turn(slow, fast)?;
    let order = t.order.expect("missing priority comparison");
    assert_eq!(order.priority(Player), a);
    assert_eq!(order.priority(Opponent), b);
    assert_eq!(t.first, first);
    Ok(())
}

#[test]
fn slower_endure_precedes_extremespeed() -> Result<()> {
    compare((ENDURE, 4), (EXTREMESPEED, 2), Player)
}

#[test]
fn faster_endure_wins_at_equal_priority() -> Result<()> {
    compare((PROTECT, 4), (ENDURE, 4), Opponent)
}

#[test]
fn slower_protect_precedes_extremespeed() -> Result<()> {
    compare((PROTECT, 4), (EXTREMESPEED, 2), Player)
}

#[test]
fn faster_protect_wins_at_equal_priority() -> Result<()> {
    compare((ENDURE, 4), (PROTECT, 4), Opponent)
}

#[test]
fn slower_extremespeed_precedes_quick_attack() -> Result<()> {
    compare((EXTREMESPEED, 2), (QUICK_ATTACK, 1), Player)
}

#[test]
fn faster_extremespeed_follows_protect() -> Result<()> {
    compare((PROTECT, 4), (EXTREMESPEED, 2), Player)
}

#[test]
fn slower_aqua_jet_precedes_tackle() -> Result<()> {
    compare((AQUA_JET, 1), (TACKLE, 0), Player)
}

#[test]
fn faster_aqua_jet_follows_extremespeed() -> Result<()> {
    compare((EXTREMESPEED, 2), (AQUA_JET, 1), Player)
}

#[test]
fn slower_bullet_punch_precedes_tackle() -> Result<()> {
    compare((BULLET_PUNCH, 1), (TACKLE, 0), Player)
}

#[test]
fn faster_bullet_punch_follows_extremespeed() -> Result<()> {
    compare((EXTREMESPEED, 2), (BULLET_PUNCH, 1), Player)
}

#[test]
fn slower_ice_shard_precedes_tackle() -> Result<()> {
    compare((ICE_SHARD, 1), (TACKLE, 0), Player)
}

#[test]
fn faster_ice_shard_follows_extremespeed() -> Result<()> {
    compare((EXTREMESPEED, 2), (ICE_SHARD, 1), Player)
}

#[test]
fn slower_mach_punch_precedes_tackle() -> Result<()> {
    compare((MACH_PUNCH, 1), (TACKLE, 0), Player)
}

#[test]
fn faster_mach_punch_follows_extremespeed() -> Result<()> {
    compare((EXTREMESPEED, 2), (MACH_PUNCH, 1), Player)
}

#[test]
fn slower_quick_attack_precedes_tackle() -> Result<()> {
    compare((QUICK_ATTACK, 1), (TACKLE, 0), Player)
}

#[test]
fn faster_quick_attack_follows_extremespeed() -> Result<()> {
    compare((EXTREMESPEED, 2), (QUICK_ATTACK, 1), Player)
}

#[test]
fn slower_sucker_punch_precedes_tackle() -> Result<()> {
    compare((SUCKER_PUNCH, 1), (TACKLE, 0), Player)
}

#[test]
fn faster_sucker_punch_follows_extremespeed() -> Result<()> {
    compare((EXTREMESPEED, 2), (SUCKER_PUNCH, 1), Player)
}

#[test]
fn slower_tackle_precedes_avalanche() -> Result<()> {
    compare((TACKLE, 0), (AVALANCHE, -4), Player)
}

#[test]
fn faster_tackle_follows_quick_attack() -> Result<()> {
    compare((QUICK_ATTACK, 1), (TACKLE, 0), Player)
}

#[test]
fn slower_avalanche_precedes_counter() -> Result<()> {
    compare((AVALANCHE, -4), (COUNTER, -5), Player)
}

#[test]
fn faster_avalanche_follows_tackle() -> Result<()> {
    compare((TACKLE, 0), (AVALANCHE, -4), Player)
}

#[test]
fn slower_counter_precedes_teleport() -> Result<()> {
    compare((COUNTER, -5), (TELEPORT, -6), Player)
}

#[test]
fn faster_counter_follows_avalanche() -> Result<()> {
    compare((AVALANCHE, -4), (COUNTER, -5), Player)
}

#[test]
fn slower_mirror_coat_precedes_teleport() -> Result<()> {
    compare((MIRROR_COAT, -5), (TELEPORT, -6), Player)
}

#[test]
fn faster_mirror_coat_follows_avalanche() -> Result<()> {
    compare((AVALANCHE, -4), (MIRROR_COAT, -5), Player)
}

#[test]
fn slower_roar_precedes_trick_room() -> Result<()> {
    compare((ROAR, -6), (TRICK_ROOM, -7), Player)
}

#[test]
fn faster_roar_follows_mirror_coat() -> Result<()> {
    compare((MIRROR_COAT, -5), (ROAR, -6), Player)
}

#[test]
fn slower_teleport_precedes_trick_room() -> Result<()> {
    compare((TELEPORT, -6), (TRICK_ROOM, -7), Player)
}

#[test]
fn faster_teleport_follows_mirror_coat() -> Result<()> {
    compare((MIRROR_COAT, -5), (TELEPORT, -6), Player)
}

#[test]
fn slower_trick_room_loses_at_equal_priority() -> Result<()> {
    compare((TRICK_ROOM, -7), (TRICK_ROOM, -7), Opponent)
}

#[test]
fn faster_trick_room_follows_roar() -> Result<()> {
    compare((ROAR, -6), (TRICK_ROOM, -7), Player)
}

#[test]
fn a_switch_precedes_protect() -> Result<()> {
    let mut b = Battle::new(
        [mon(SNORLAX, [SPLASH]), mon(MEW, [SPLASH])],
        mon(JOLTEON, [PROTECT]),
    )?;
    let t = b.turn(switch(2), PROTECT)?;
    assert_eq!(t.first, Player);
    assert_eq!(t.order.unwrap().priority(Player), 10);
    Ok(())
}

#[test]
fn an_ordinary_action_follows_protect() -> Result<()> {
    let mut b = Battle::new(mon(SNORLAX, [SPLASH]), mon(JOLTEON, [PROTECT]))?;
    let t = b.turn(SPLASH, PROTECT)?;
    assert_eq!(t.first, Opponent);
    assert_eq!(t.order.unwrap().priority(Player), 0);
    Ok(())
}

#[test]
fn a_bag_item_precedes_extremespeed() -> Result<()> {
    let mut b = Battle::builder(mon(SNORLAX, [SPLASH]).hp(90), mon(JOLTEON, [EXTREMESPEED]))
        .bag([(item::POTION, 1)])
        .start()?;
    let t = b.turn(use_item(item::POTION).on(1), EXTREMESPEED)?;
    assert_eq!(t.first, Player);
    assert_eq!(t.order.unwrap().priority(Player), 10);
    Ok(())
}

#[test]
fn a_priority_attack_follows_a_trainer_switch() -> Result<()> {
    let mut b = Battle::new(
        mon(JOLTEON, [EXTREMESPEED]),
        [mon(SNORLAX, [SPLASH]), mon(MEW, [SPLASH])],
    )?;
    let t = b.turn(EXTREMESPEED, switch(2))?;
    assert_eq!(t.first, Opponent);
    assert_eq!(t.order.unwrap().priority(Opponent), 10);
    Ok(())
}

#[test]
fn a_successful_escape_skips_priority() -> Result<()> {
    let mut b = Battle::wild(mon(JOLTEON, [SPLASH]), mon(SNORLAX, [QUICK_ATTACK]))?;
    let t = b.turn(Run, QUICK_ATTACK)?;
    assert_eq!(t.after.outcome, Outcome::Escaped);
    assert!(t.order.is_none());
    Ok(())
}

#[test]
fn a_failed_escape_still_compares_actions() -> Result<()> {
    let mut b = Battle::wild(mon(SNORLAX, [SPLASH]), mon(JOLTEON, [QUICK_ATTACK]))?;
    let t = b.escape_roll(255).turn(Run, QUICK_ATTACK)?;
    assert_eq!(t.after.outcome, Outcome::InProgress);
    assert!(t.order.is_some());
    Ok(())
}
