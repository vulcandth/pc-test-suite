use super::*;
use item::{NO_ITEM, ORAN_BERRY};

fn exchange(player: Species, opponent: Species, first: Side) -> Result<()> {
    let mut b = Battle::new(mon(player, [SEISMIC_TOSS]), mon(opponent, [DRAGON_RAGE]))?;
    let t = b.turn(SEISMIC_TOSS, DRAGON_RAGE)?;
    assert_eq!(t.hits.len(), 2);
    assert_eq!(t.hits[0].user, first);
    assert_eq!(t.hits[1].user, first.other());
    for (side, movement, damage) in [(Player, SEISMIC_TOSS, 50), (Opponent, DRAGON_RAGE, 40)] {
        let hit = t.hits_by(side).next().unwrap();
        assert_eq!(hit.target, side.other());
        assert_eq!(hit.movement, movement);
        assert_eq!(hit.damage(), damage);
        assert_eq!(hit.substitute_damage(), 0);
    }
    Ok(())
}

#[test]
fn the_faster_player_hits_first() -> Result<()> {
    exchange(MEW, SNORLAX, Player)
}

#[test]
fn the_faster_opponent_hits_first() -> Result<()> {
    exchange(SNORLAX, MEW, Opponent)
}

fn heal(item: Item, hp: u16, after: u16, held: Item) -> Result<()> {
    let mut b = Battle::new(
        mon(MEW, [DRAGON_RAGE]),
        mon(EEVEE, [SPLASH]).hp(hp).item(item),
    )?;
    let t = b.turn(DRAGON_RAGE, SPLASH)?;
    let hit = t.hits[0];
    assert_eq!(hit.hp_before, hp);
    assert_eq!(hit.hp_after, hp - 40);
    assert_eq!(hit.damage(), 40);
    assert_eq!(hit.hp_after_items, after);
    assert_eq!(t.after.opponent.item, held);
    Ok(())
}

#[test]
fn the_berry_heals_after_damage_at_half_hp() -> Result<()> {
    heal(ORAN_BERRY, 105, 75, NO_ITEM)
}

#[test]
fn the_berry_stays_unused_one_hp_above_half() -> Result<()> {
    heal(ORAN_BERRY, 106, 66, ORAN_BERRY)
}

#[test]
fn there_is_no_recovery_without_the_berry() -> Result<()> {
    heal(NO_ITEM, 105, 65, NO_ITEM)
}

#[test]
fn the_berry_cannot_prevent_a_knockout() -> Result<()> {
    heal(ORAN_BERRY, 40, 0, ORAN_BERRY)
}

fn low(movement: Move, hp: u16, loss: u16) -> Result<()> {
    let mut b = Battle::new(mon(MEW, [movement]), mon(EEVEE, [SPLASH]).hp(hp))?;
    let t = b.turn(movement, SPLASH)?;
    assert_eq!(t.hits.len(), 1);
    assert_eq!(t.hits[0].damage(), loss);
    assert_eq!(t.hits[0].survival, None);
    Ok(())
}

#[test]
fn damage_cannot_exceed_remaining_hp() -> Result<()> {
    low(DRAGON_RAGE, 3, 3)
}

#[test]
fn a_nonlethal_hit_keeps_its_full_damage() -> Result<()> {
    low(DRAGON_RAGE, 41, 40)
}

#[test]
fn false_swipe_can_hit_for_zero_at_one_hp() -> Result<()> {
    low(FALSE_SWIPE, 1, 0)
}

#[test]
fn tackle_can_remove_the_last_hp() -> Result<()> {
    low(TACKLE, 1, 1)
}

fn skip(target: Species, action: Move, hit: bool) -> Result<()> {
    let mut b = Battle::new(mon(MEW, [TACKLE]), mon(target, [action]))?;
    let t = b.turn(TACKLE, action)?;
    assert_eq!(t.hits.len(), usize::from(hit));
    assert_eq!(t.after.opponent.hp < t.before.opponent.hp, hit);
    Ok(())
}

#[test]
fn a_type_immunity_has_no_hit() -> Result<()> {
    skip(GASTLY, SPLASH, false)
}

#[test]
fn a_neutral_target_registers_a_hit() -> Result<()> {
    skip(EEVEE, SPLASH, true)
}

#[test]
fn protect_has_no_hit() -> Result<()> {
    skip(EEVEE, PROTECT, false)
}

#[test]
fn endure_registers_the_hit() -> Result<()> {
    skip(EEVEE, ENDURE, true)
}

fn departure(movement: Move, slot: u8) -> Result<()> {
    let mut b = Battle::new(
        mon(MEW, [movement]),
        [mon(SNORLAX, [SPLASH]), mon(EEVEE, [SPLASH])],
    )?;
    let t = b.turn(movement, switch(2))?;
    assert_eq!(t.hits.len(), 1);
    assert_eq!(t.hits[0].target_slot, slot);
    assert_eq!(t.hits[0].hp_after, b.party(Opponent, slot)?.hp);
    Ok(())
}

#[test]
fn pursuit_records_the_member_that_leaves() -> Result<()> {
    departure(PURSUIT, 1)
}

#[test]
fn tackle_records_the_replacement() -> Result<()> {
    departure(TACKLE, 2)
}

#[test]
fn a_miss_has_a_roll_and_no_hit() -> Result<()> {
    let mut b = Battle::new(mon(MEW, [AQUA_TAIL]), mon(SNORLAX, [SPLASH]))?;
    let t = b.accuracy_roll(Player, 90).turn(AQUA_TAIL, SPLASH)?;
    assert_eq!(t.accuracy_checks.len(), 1);
    assert!(t.hits.is_empty());
    Ok(())
}

#[test]
fn a_guaranteed_hit_has_no_roll() -> Result<()> {
    let mut b = Battle::new(mon(MEW, [SWIFT]), mon(SNORLAX, [SPLASH]))?;
    let t = b.turn(SWIFT, SPLASH)?;
    assert!(t.accuracy_checks.is_empty());
    assert_eq!(t.hits.len(), 1);
    Ok(())
}

#[test]
fn recoil_is_not_an_extra_strike() -> Result<()> {
    let mut b = Battle::new(mon(MEW, [DOUBLE_EDGE]), mon(SNORLAX, [SPLASH]))?;
    let t = b.turn(DOUBLE_EDGE, SPLASH)?;
    assert!(t.after.player.hp < t.before.player.hp);
    assert_eq!(t.hits.len(), 1);
    assert_eq!(t.hits[0].target, Opponent);
    Ok(())
}

#[test]
fn poison_damage_has_no_hit() -> Result<()> {
    let mut b = Battle::new(
        mon(MEW, [SPLASH]).status(Status::Poison),
        mon(SNORLAX, [SPLASH]),
    )?;
    let t = b.turn(SPLASH, SPLASH)?;
    assert!(t.after.player.hp < t.before.player.hp);
    assert!(t.hits.is_empty());
    Ok(())
}

#[test]
fn a_delayed_attack_belongs_to_the_turn_of_impact() -> Result<()> {
    let mut b = Battle::new(mon(MEW, [FUTURE_SIGHT, SPLASH]), mon(SNORLAX, [SPLASH]))?;
    assert!(b.turn(FUTURE_SIGHT, SPLASH)?.hits.is_empty());
    assert!(b.turn(SPLASH, SPLASH)?.hits.is_empty());
    let t = b.turn(SPLASH, SPLASH)?;
    assert_eq!(t.hits.len(), 1);
    assert_eq!(t.hits[0].movement, FUTURE_SIGHT);
    assert_eq!(
        t.hits[0].damage(),
        t.before_residual.opponent.hp - t.after.opponent.hp
    );
    Ok(())
}

#[test]
fn a_second_future_sight_fails_while_the_first_is_pending() -> Result<()> {
    let mut b = Battle::new(mon(MEW, [FUTURE_SIGHT]), mon(SNORLAX, [SPLASH]))?;
    b.turn(FUTURE_SIGHT, SPLASH)?;
    let t = b.turn(FUTURE_SIGHT, SPLASH)?;
    t.messages.assert_contains("failed");
    assert!(t.hits.is_empty());
    Ok(())
}
