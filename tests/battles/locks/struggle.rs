use super::*;
use ability::{ANGER_POINT, GORILLA_TACTICS, MAGIC_GUARD, ROCK_HEAD};
use item::{CHOICE_BAND, CHOICE_SCARF, CHOICE_SPECS, NO_ITEM};

fn empty(side: Side, held: Item, ability: Ability, first_pp: u8, expected: Move) -> Result<()> {
    let user = mon(PRIMEAPE, [GROWL, TACKLE])
        .level(25)
        .item(held)
        .ability(ability)
        .pp(TACKLE, first_pp)
        .pp_ups(TACKLE, 3);
    let mut b = battle(side, user, mon(SNORLAX, [SPLASH]))?;
    play(&mut b, side, TACKLE, SPLASH)?;
    assert_eq!(b.fight_menu(side)?.actions, [Action::Move(expected)]);
    let t = play(&mut b, side, expected, SPLASH)?;
    assert_eq!(t.hits[0].movement, expected);
    let active = t.after.active(side);
    assert_eq!(active.pp(GROWL), t.before.active(side).pp(GROWL));
    assert_eq!(active.pp(TACKLE), 0);
    assert_eq!(active.pp_ups(TACKLE), 3);
    assert_eq!(b.fight_menu(side)?.actions, [Action::Move(STRUGGLE)]);
    Ok(())
}

#[test]
#[ignore = "The Choice item selects a different move slot. See docs/regressions.md."]
fn player_band_requires_struggle_when_the_locked_move_is_empty() -> Result<()> {
    empty(Player, CHOICE_BAND, ANGER_POINT, 1, STRUGGLE)
}

#[test]
#[ignore = "The Choice item selects a different move slot. See docs/regressions.md."]
fn player_band_allows_the_last_pp_of_the_locked_move() -> Result<()> {
    empty(Player, CHOICE_BAND, ANGER_POINT, 2, TACKLE)
}

#[test]
fn player_specs_requires_struggle_when_the_locked_move_is_empty() -> Result<()> {
    empty(Player, CHOICE_SPECS, ANGER_POINT, 1, STRUGGLE)
}

#[test]
#[ignore = "The Choice item selects a different move slot. See docs/regressions.md."]
fn player_specs_allows_the_last_pp_of_the_locked_move() -> Result<()> {
    empty(Player, CHOICE_SPECS, ANGER_POINT, 2, TACKLE)
}

#[test]
fn player_scarf_requires_struggle_when_the_locked_move_is_empty() -> Result<()> {
    empty(Player, CHOICE_SCARF, ANGER_POINT, 1, STRUGGLE)
}

#[test]
#[ignore = "The Choice item selects a different move slot. See docs/regressions.md."]
fn player_scarf_allows_the_last_pp_of_the_locked_move() -> Result<()> {
    empty(Player, CHOICE_SCARF, ANGER_POINT, 2, TACKLE)
}

#[test]
#[ignore = "Gorilla Tactics does not lock the move that the attacker used. See docs/regressions.md."]
fn player_gorilla_tactics_requires_struggle_when_the_locked_move_is_empty() -> Result<()> {
    empty(Player, NO_ITEM, GORILLA_TACTICS, 1, STRUGGLE)
}

#[test]
#[ignore = "Gorilla Tactics does not lock the move that the attacker used. See docs/regressions.md."]
fn player_gorilla_tactics_allows_the_last_pp_of_the_locked_move() -> Result<()> {
    empty(Player, NO_ITEM, GORILLA_TACTICS, 2, TACKLE)
}

#[test]
#[ignore = "The Choice item selects a different move slot. See docs/regressions.md."]
fn opponent_band_requires_struggle_when_the_locked_move_is_empty() -> Result<()> {
    empty(Opponent, CHOICE_BAND, ANGER_POINT, 1, STRUGGLE)
}

#[test]
#[ignore = "The Choice item selects a different move slot. See docs/regressions.md."]
fn opponent_band_allows_the_last_pp_of_the_locked_move() -> Result<()> {
    empty(Opponent, CHOICE_BAND, ANGER_POINT, 2, TACKLE)
}

#[test]
fn opponent_specs_requires_struggle_when_the_locked_move_is_empty() -> Result<()> {
    empty(Opponent, CHOICE_SPECS, ANGER_POINT, 1, STRUGGLE)
}

#[test]
#[ignore = "The Choice item selects a different move slot. See docs/regressions.md."]
fn opponent_specs_allows_the_last_pp_of_the_locked_move() -> Result<()> {
    empty(Opponent, CHOICE_SPECS, ANGER_POINT, 2, TACKLE)
}

#[test]
fn opponent_scarf_requires_struggle_when_the_locked_move_is_empty() -> Result<()> {
    empty(Opponent, CHOICE_SCARF, ANGER_POINT, 1, STRUGGLE)
}

#[test]
#[ignore = "The Choice item selects a different move slot. See docs/regressions.md."]
fn opponent_scarf_allows_the_last_pp_of_the_locked_move() -> Result<()> {
    empty(Opponent, CHOICE_SCARF, ANGER_POINT, 2, TACKLE)
}

#[test]
#[ignore = "Gorilla Tactics does not lock the move that the attacker used. See docs/regressions.md."]
fn opponent_gorilla_tactics_requires_struggle_when_the_locked_move_is_empty() -> Result<()> {
    empty(Opponent, NO_ITEM, GORILLA_TACTICS, 1, STRUGGLE)
}

#[test]
#[ignore = "Gorilla Tactics does not lock the move that the attacker used. See docs/regressions.md."]
fn opponent_gorilla_tactics_allows_the_last_pp_of_the_locked_move() -> Result<()> {
    empty(Opponent, NO_ITEM, GORILLA_TACTICS, 2, TACKLE)
}

fn quarter(side: Side, hp_evs: u8, hp: u16, cost: u16) -> Result<()> {
    let user = mon(EEVEE, [TACKLE])
        .evs([hp_evs, 0, 0, 0, 0, 0])
        .pp(TACKLE, 0);
    let mut b = battle(side, user, mon(SNORLAX, [SPLASH]))?;
    let t = play(&mut b, side, STRUGGLE, SPLASH)?;
    let active = t.after.active(side);
    assert_eq!(active.max_hp, hp);
    assert_eq!(hp - active.hp, cost);
    Ok(())
}

#[test]
fn player_recoil_rounds_up_at_half_hp() -> Result<()> {
    quarter(Player, 0, 130, 33)
}

#[test]
fn player_recoil_rounds_up_at_three_quarters() -> Result<()> {
    quarter(Player, 8, 131, 33)
}

#[test]
fn player_recoil_is_exact_at_132_hp() -> Result<()> {
    quarter(Player, 16, 132, 33)
}

#[test]
fn player_recoil_rounds_down_at_one_quarter() -> Result<()> {
    quarter(Player, 24, 133, 33)
}

#[test]
fn opponent_recoil_rounds_up_at_half_hp() -> Result<()> {
    quarter(Opponent, 0, 130, 33)
}

#[test]
fn opponent_recoil_rounds_up_at_three_quarters() -> Result<()> {
    quarter(Opponent, 8, 131, 33)
}

#[test]
fn opponent_recoil_is_exact_at_132_hp() -> Result<()> {
    quarter(Opponent, 16, 132, 33)
}

#[test]
fn opponent_recoil_rounds_down_at_one_quarter() -> Result<()> {
    quarter(Opponent, 24, 133, 33)
}

fn recoil(species: Species, ability: Ability, movement: Move, hurts: bool) -> Result<()> {
    let mut b = Battle::new(
        mon(species, [DOUBLE_EDGE])
            .pp(DOUBLE_EDGE, u8::from(movement != STRUGGLE))
            .ability(ability),
        mon(SNORLAX, [SPLASH]),
    )?;
    let t = b.turn(movement, SPLASH)?;
    assert_eq!(t.hits.len(), 1);
    assert_eq!(t.after.player.hp < t.before.player.hp, hurts);
    Ok(())
}

#[test]
fn magic_guard_cannot_prevent_struggle_recoil() -> Result<()> {
    recoil(CLEFAIRY, MAGIC_GUARD, STRUGGLE, true)
}

#[test]
fn magic_guard_prevents_double_edge_recoil() -> Result<()> {
    recoil(CLEFAIRY, MAGIC_GUARD, DOUBLE_EDGE, false)
}

#[test]
fn rock_head_cannot_prevent_struggle_recoil() -> Result<()> {
    recoil(AERODACTYL, ROCK_HEAD, STRUGGLE, true)
}

#[test]
fn rock_head_prevents_double_edge_recoil() -> Result<()> {
    recoil(AERODACTYL, ROCK_HEAD, DOUBLE_EDGE, false)
}

fn target(species: Species, reply: Move, movement: Move, hits: bool) -> Result<()> {
    let user = mon(EEVEE, [TACKLE]).pp(TACKLE, u8::from(movement == TACKLE));
    let mut b = Battle::new(user, mon(species, [reply]))?;
    let t = b.turn(movement, reply)?;
    assert_eq!(t.hits.len(), usize::from(hits));
    assert_eq!(
        t.after.player.hp < t.before.player.hp,
        hits && movement == STRUGGLE
    );
    Ok(())
}

#[test]
fn struggle_hits_a_ghost() -> Result<()> {
    target(GASTLY, SPLASH, STRUGGLE, true)
}

#[test]
fn tackle_cannot_hit_a_ghost() -> Result<()> {
    target(GASTLY, SPLASH, TACKLE, false)
}

#[test]
fn protect_stops_struggle_and_recoil() -> Result<()> {
    target(SNORLAX, PROTECT, STRUGGLE, false)
}

#[test]
fn endure_permits_struggle_and_recoil() -> Result<()> {
    target(SNORLAX, ENDURE, STRUGGLE, true)
}

fn accuracy(movement: Move, hit: bool) -> Result<()> {
    let mut b = Battle::builder(
        mon(EEVEE, [TACKLE]).pp(TACKLE, u8::from(movement == TACKLE)),
        mon(SNORLAX, [SPLASH]),
    )
    .stage(Player, Accuracy, -6)
    .stage(Opponent, Evasion, 6)
    .start()?;
    if movement == TACKLE {
        b.accuracy_roll(Player, 99);
    }
    let t = b.turn(movement, SPLASH)?;
    assert_eq!(t.accuracy_checks.is_empty(), movement == STRUGGLE);
    assert_eq!(t.hits.len(), usize::from(hit));
    Ok(())
}

#[test]
fn struggle_ignores_accuracy_and_evasion() -> Result<()> {
    accuracy(STRUGGLE, true)
}

#[test]
fn tackle_can_miss_after_stat_changes() -> Result<()> {
    accuracy(TACKLE, false)
}
