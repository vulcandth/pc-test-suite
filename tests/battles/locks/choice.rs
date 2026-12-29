use super::*;
use ability::{ANGER_POINT, GORILLA_TACTICS};
use item::{CHOICE_BAND, CHOICE_SCARF, CHOICE_SPECS, NO_ITEM};

fn holder(held: Item, ability: Ability) -> Mon {
    mon(PRIMEAPE, [WATER_GUN, TACKLE])
        .level(35)
        .ability(ability)
        .item(held)
}

fn initial(
    side: Side,
    held: Item,
    ability: Ability,
    condition: Status,
    roll: Option<u8>,
    used: bool,
) -> Result<()> {
    let mut b = battle(
        side,
        holder(held, ability).status(condition),
        mon(SNORLAX, [SPLASH]),
    )?;
    if let Some(value) = roll {
        b.rolls([value]);
    }
    let t = play(&mut b, side, TACKLE, SPLASH)?;
    let user = t.after.active(side);
    assert_eq!(
        t.before.active(side).pp(TACKLE) - user.pp(TACKLE),
        u8::from(used)
    );
    assert_eq!(t.hits.len(), usize::from(used));
    check(&b, side, ability, used)
}

fn check(b: &Battle, side: Side, ability: Ability, locked: bool) -> Result<()> {
    let menu = b.fight_menu(side)?;
    assert_eq!(b.state().active(side).encored_move, None);
    assert_eq!(menu.actions.last(), Some(&Action::Move(TACKLE)));
    assert_eq!(menu.actions.len(), if locked { 1 } else { 2 });
    if locked {
        let reason = if ability == GORILLA_TACTICS {
            MoveRestriction::GorillaTactics
        } else {
            MoveRestriction::ChoiceItem
        };
        assert_eq!(menu.blocked, [(WATER_GUN, reason)]);
    } else {
        assert!(menu.blocked.is_empty());
    }
    b.check_action(side, TACKLE)
}

#[test]
fn player_band_permits_another_move_after_sleep_stops_the_first() -> Result<()> {
    initial(
        Player,
        CHOICE_BAND,
        ANGER_POINT,
        Status::Sleep(2),
        None,
        false,
    )
}

#[test]
#[ignore = "The Choice item selects a different move slot. See docs/regressions.md."]
fn player_band_locks_the_move_on_waking() -> Result<()> {
    initial(
        Player,
        CHOICE_BAND,
        ANGER_POINT,
        Status::Sleep(1),
        None,
        true,
    )
}

#[test]
fn opponent_band_permits_another_move_after_sleep_stops_the_first() -> Result<()> {
    initial(
        Opponent,
        CHOICE_BAND,
        ANGER_POINT,
        Status::Sleep(2),
        None,
        false,
    )
}

#[test]
#[ignore = "The Choice item selects a different move slot. See docs/regressions.md."]
fn opponent_band_locks_the_move_on_waking() -> Result<()> {
    initial(
        Opponent,
        CHOICE_BAND,
        ANGER_POINT,
        Status::Sleep(1),
        None,
        true,
    )
}

#[test]
fn player_specs_permits_another_move_after_sleep_stops_the_first() -> Result<()> {
    initial(
        Player,
        CHOICE_SPECS,
        ANGER_POINT,
        Status::Sleep(2),
        None,
        false,
    )
}

#[test]
#[ignore = "The Choice item selects a different move slot. See docs/regressions.md."]
fn player_specs_locks_the_move_on_waking() -> Result<()> {
    initial(
        Player,
        CHOICE_SPECS,
        ANGER_POINT,
        Status::Sleep(1),
        None,
        true,
    )
}

#[test]
fn opponent_specs_permits_another_move_after_sleep_stops_the_first() -> Result<()> {
    initial(
        Opponent,
        CHOICE_SPECS,
        ANGER_POINT,
        Status::Sleep(2),
        None,
        false,
    )
}

#[test]
#[ignore = "The Choice item selects a different move slot. See docs/regressions.md."]
fn opponent_specs_locks_the_move_on_waking() -> Result<()> {
    initial(
        Opponent,
        CHOICE_SPECS,
        ANGER_POINT,
        Status::Sleep(1),
        None,
        true,
    )
}

#[test]
fn player_scarf_permits_another_move_after_sleep_stops_the_first() -> Result<()> {
    initial(
        Player,
        CHOICE_SCARF,
        ANGER_POINT,
        Status::Sleep(2),
        None,
        false,
    )
}

#[test]
#[ignore = "The Choice item selects a different move slot. See docs/regressions.md."]
fn player_scarf_locks_the_move_on_waking() -> Result<()> {
    initial(
        Player,
        CHOICE_SCARF,
        ANGER_POINT,
        Status::Sleep(1),
        None,
        true,
    )
}

#[test]
fn opponent_scarf_permits_another_move_after_sleep_stops_the_first() -> Result<()> {
    initial(
        Opponent,
        CHOICE_SCARF,
        ANGER_POINT,
        Status::Sleep(2),
        None,
        false,
    )
}

#[test]
#[ignore = "The Choice item selects a different move slot. See docs/regressions.md."]
fn opponent_scarf_locks_the_move_on_waking() -> Result<()> {
    initial(
        Opponent,
        CHOICE_SCARF,
        ANGER_POINT,
        Status::Sleep(1),
        None,
        true,
    )
}

#[test]
fn player_gorilla_tactics_permits_another_move_after_sleep_stops_the_first() -> Result<()> {
    initial(
        Player,
        NO_ITEM,
        GORILLA_TACTICS,
        Status::Sleep(2),
        None,
        false,
    )
}

#[test]
#[ignore = "Gorilla Tactics does not lock the move that the attacker used. See docs/regressions.md."]
fn player_gorilla_tactics_locks_the_move_on_waking() -> Result<()> {
    initial(
        Player,
        NO_ITEM,
        GORILLA_TACTICS,
        Status::Sleep(1),
        None,
        true,
    )
}

#[test]
fn opponent_gorilla_tactics_permits_another_move_after_sleep_stops_the_first() -> Result<()> {
    initial(
        Opponent,
        NO_ITEM,
        GORILLA_TACTICS,
        Status::Sleep(2),
        None,
        false,
    )
}

#[test]
#[ignore = "Gorilla Tactics does not lock the move that the attacker used. See docs/regressions.md."]
fn opponent_gorilla_tactics_locks_the_move_on_waking() -> Result<()> {
    initial(
        Opponent,
        NO_ITEM,
        GORILLA_TACTICS,
        Status::Sleep(1),
        None,
        true,
    )
}

#[test]
fn band_permits_another_move_after_full_paralysis() -> Result<()> {
    initial(
        Player,
        CHOICE_BAND,
        ANGER_POINT,
        Status::Paralysis,
        Some(63),
        false,
    )
}

#[test]
#[ignore = "The Choice item selects a different move slot. See docs/regressions.md."]
fn band_locks_the_move_if_paralysis_permits_the_attack() -> Result<()> {
    initial(
        Player,
        CHOICE_BAND,
        ANGER_POINT,
        Status::Paralysis,
        Some(64),
        true,
    )
}

#[test]
fn band_permits_another_move_after_freeze_stops_the_first() -> Result<()> {
    initial(
        Opponent,
        CHOICE_BAND,
        ANGER_POINT,
        Status::Freeze,
        Some(1),
        false,
    )
}

#[test]
#[ignore = "The Choice item selects a different move slot. See docs/regressions.md."]
fn band_locks_the_move_after_a_thaw() -> Result<()> {
    initial(
        Opponent,
        CHOICE_BAND,
        ANGER_POINT,
        Status::Freeze,
        Some(0),
        true,
    )
}

#[test]
fn gorilla_tactics_permits_another_move_after_full_paralysis() -> Result<()> {
    initial(
        Player,
        NO_ITEM,
        GORILLA_TACTICS,
        Status::Paralysis,
        Some(63),
        false,
    )
}

#[test]
#[ignore = "Gorilla Tactics does not lock the move that the attacker used. See docs/regressions.md."]
fn gorilla_tactics_locks_the_move_if_paralysis_permits_the_attack() -> Result<()> {
    initial(
        Player,
        NO_ITEM,
        GORILLA_TACTICS,
        Status::Paralysis,
        Some(64),
        true,
    )
}

#[test]
fn gorilla_tactics_permits_another_move_after_freeze_stops_the_first() -> Result<()> {
    initial(
        Opponent,
        NO_ITEM,
        GORILLA_TACTICS,
        Status::Freeze,
        Some(1),
        false,
    )
}

#[test]
#[ignore = "Gorilla Tactics does not lock the move that the attacker used. See docs/regressions.md."]
fn gorilla_tactics_locks_the_move_after_a_thaw() -> Result<()> {
    initial(
        Opponent,
        NO_ITEM,
        GORILLA_TACTICS,
        Status::Freeze,
        Some(0),
        true,
    )
}

fn flinch(side: Side, held: Item, ability: Ability, value: u8, used: bool) -> Result<()> {
    let mut b = battle(
        side,
        holder(held, ability),
        mon(RAICHU, [BITE]).ability(ability::NO_GUARD),
    )?;
    b.roll_in(24, 23).roll_in(100, value);
    let t = play(&mut b, side, TACKLE, BITE)?;
    assert_eq!(t.first, side.other());
    assert_eq!(t.after_first.active(side).flinched(), !used);
    assert_eq!(t.hits_by(side).count(), usize::from(used));
    assert_eq!(
        t.before.active(side).pp(TACKLE) - t.after.active(side).pp(TACKLE),
        u8::from(used)
    );
    check(&b, side, ability, used)
}

#[test]
fn player_band_permits_another_move_after_a_flinch() -> Result<()> {
    flinch(Player, CHOICE_BAND, ANGER_POINT, 29, false)
}

#[test]
#[ignore = "The Choice item selects a different move slot. See docs/regressions.md."]
fn player_band_locks_the_move_without_a_flinch() -> Result<()> {
    flinch(Player, CHOICE_BAND, ANGER_POINT, 30, true)
}

#[test]
fn opponent_band_permits_another_move_after_a_flinch() -> Result<()> {
    flinch(Opponent, CHOICE_BAND, ANGER_POINT, 29, false)
}

#[test]
#[ignore = "The Choice item selects a different move slot. See docs/regressions.md."]
fn opponent_band_locks_the_move_without_a_flinch() -> Result<()> {
    flinch(Opponent, CHOICE_BAND, ANGER_POINT, 30, true)
}

#[test]
fn player_gorilla_tactics_permits_another_move_after_a_flinch() -> Result<()> {
    flinch(Player, NO_ITEM, GORILLA_TACTICS, 29, false)
}

#[test]
#[ignore = "Gorilla Tactics does not lock the move that the attacker used. See docs/regressions.md."]
fn player_gorilla_tactics_locks_the_move_without_a_flinch() -> Result<()> {
    flinch(Player, NO_ITEM, GORILLA_TACTICS, 30, true)
}

#[test]
fn opponent_gorilla_tactics_permits_another_move_after_a_flinch() -> Result<()> {
    flinch(Opponent, NO_ITEM, GORILLA_TACTICS, 29, false)
}

#[test]
#[ignore = "Gorilla Tactics does not lock the move that the attacker used. See docs/regressions.md."]
fn opponent_gorilla_tactics_locks_the_move_without_a_flinch() -> Result<()> {
    flinch(Opponent, NO_ITEM, GORILLA_TACTICS, 30, true)
}

fn attempt(held: Item, ability: Ability, reply: Move, missed: bool) -> Result<()> {
    let mut b = Battle::new(
        mon(PRIMEAPE, [WATER_GUN, AQUA_TAIL])
            .ability(ability)
            .item(held),
        mon(SNORLAX, [reply]),
    )?;
    if reply != PROTECT {
        b.accuracy_roll(Player, if missed { 90 } else { 89 });
    }
    let t = b.turn(AQUA_TAIL, reply)?;
    assert_eq!(t.hits.is_empty(), missed || reply == PROTECT);
    assert_eq!(b.fight_menu(Player)?.actions, [Action::Move(AQUA_TAIL)]);
    Ok(())
}

#[test]
#[ignore = "The Choice item selects a different move slot. See docs/regressions.md."]
fn band_locks_a_hit() -> Result<()> {
    attempt(CHOICE_BAND, ANGER_POINT, SPLASH, false)
}

#[test]
#[ignore = "The Choice item selects a different move slot. See docs/regressions.md."]
fn band_locks_a_miss() -> Result<()> {
    attempt(CHOICE_BAND, ANGER_POINT, SPLASH, true)
}

#[test]
#[ignore = "The Choice item selects a different move slot. See docs/regressions.md."]
fn band_locks_an_attack_into_protect() -> Result<()> {
    attempt(CHOICE_BAND, ANGER_POINT, PROTECT, false)
}

#[test]
#[ignore = "The Choice item selects a different move slot. See docs/regressions.md."]
fn specs_locks_a_hit() -> Result<()> {
    attempt(CHOICE_SPECS, ANGER_POINT, SPLASH, false)
}

#[test]
#[ignore = "The Choice item selects a different move slot. See docs/regressions.md."]
fn specs_locks_a_miss() -> Result<()> {
    attempt(CHOICE_SPECS, ANGER_POINT, SPLASH, true)
}

#[test]
#[ignore = "The Choice item selects a different move slot. See docs/regressions.md."]
fn specs_locks_an_attack_into_protect() -> Result<()> {
    attempt(CHOICE_SPECS, ANGER_POINT, PROTECT, false)
}

#[test]
#[ignore = "The Choice item selects a different move slot. See docs/regressions.md."]
fn scarf_locks_a_hit() -> Result<()> {
    attempt(CHOICE_SCARF, ANGER_POINT, SPLASH, false)
}

#[test]
#[ignore = "The Choice item selects a different move slot. See docs/regressions.md."]
fn scarf_locks_a_miss() -> Result<()> {
    attempt(CHOICE_SCARF, ANGER_POINT, SPLASH, true)
}

#[test]
#[ignore = "The Choice item selects a different move slot. See docs/regressions.md."]
fn scarf_locks_an_attack_into_protect() -> Result<()> {
    attempt(CHOICE_SCARF, ANGER_POINT, PROTECT, false)
}

#[test]
#[ignore = "Gorilla Tactics does not lock the move that the attacker used. See docs/regressions.md."]
fn gorilla_tactics_locks_a_hit() -> Result<()> {
    attempt(NO_ITEM, GORILLA_TACTICS, SPLASH, false)
}

#[test]
#[ignore = "Gorilla Tactics does not lock the move that the attacker used. See docs/regressions.md."]
fn gorilla_tactics_locks_a_miss() -> Result<()> {
    attempt(NO_ITEM, GORILLA_TACTICS, SPLASH, true)
}

#[test]
#[ignore = "Gorilla Tactics does not lock the move that the attacker used. See docs/regressions.md."]
fn gorilla_tactics_locks_an_attack_into_protect() -> Result<()> {
    attempt(NO_ITEM, GORILLA_TACTICS, PROTECT, false)
}
