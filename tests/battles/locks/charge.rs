use super::*;
use ability::{INSOMNIA, PRESSURE};
use item::{NO_ITEM, POWER_HERB};

fn prepare(
    side: Side,
    movement: Move,
    held: Item,
    status: Status,
    ability: Ability,
) -> Result<Battle> {
    let user = mon(EEVEE, [SPLASH, movement])
        .status(status)
        .item(held)
        .pp(movement, 3);
    let foe = mon(MEWTWO, [SPLASH, PROTECT]).ability(ability);
    battle(side, [user, mon(MAGIKARP, [SPLASH])], foe)
}

fn check_lock(b: &Battle, side: Side, movement: Move) -> Result<()> {
    let active = b.state().active(side);
    assert!(active.charging());
    assert_eq!(active.airborne(), movement == FLY);
    assert_eq!(active.underground(), movement == DIG);
    assert_eq!(b.fight_menu(side)?.actions, [Continue]);
    assert!(b.check_action(side, switch(2)).is_err());
    b.check_action(side, Continue)
}

fn free(b: &Battle, side: Side) -> Result<()> {
    let active = b.state().active(side);
    assert!(!active.charging());
    assert!(!active.underground());
    assert!(!active.airborne());
    assert!(b.check_action(side, Continue).is_err());
    b.check_action(side, SPLASH)?;
    b.check_action(side, switch(2))
}

fn cost(side: Side, movement: Move, ability: Ability, left: u8) -> Result<()> {
    let mut b = prepare(side, movement, NO_ITEM, Status::Healthy, ability)?;
    let t = play(&mut b, side, movement, SPLASH)?;
    assert!(t.hits.is_empty());
    check_lock(&b, side, movement)?;
    assert_eq!(t.after.active(side).pp(movement), left);
    let t = play(&mut b, side, Continue, SPLASH)?;
    assert_eq!(t.hits.len(), 1);
    assert_eq!(t.hits[0].movement, movement);
    assert_eq!(t.after.active(side).pp(movement), left);
    assert_eq!(b.party(side, 1)?.pp(movement), left);
    free(&b, side)
}

#[test]
fn player_fly_pays_one_pp_on_the_charge_turn() -> Result<()> {
    cost(Player, FLY, INSOMNIA, 2)
}

#[test]
fn player_fly_pays_pressure_once_on_the_charge_turn() -> Result<()> {
    cost(Player, FLY, PRESSURE, 1)
}

#[test]
fn player_dig_pays_one_pp_on_the_charge_turn() -> Result<()> {
    cost(Player, DIG, INSOMNIA, 2)
}

#[test]
fn player_dig_pays_pressure_once_on_the_charge_turn() -> Result<()> {
    cost(Player, DIG, PRESSURE, 1)
}

#[test]
fn player_solar_beam_pays_one_pp_on_the_charge_turn() -> Result<()> {
    cost(Player, SOLAR_BEAM, INSOMNIA, 2)
}

#[test]
fn player_solar_beam_pays_pressure_once_on_the_charge_turn() -> Result<()> {
    cost(Player, SOLAR_BEAM, PRESSURE, 1)
}

#[test]
fn opponent_fly_pays_one_pp_on_the_charge_turn() -> Result<()> {
    cost(Opponent, FLY, INSOMNIA, 2)
}

#[test]
fn opponent_fly_pays_pressure_once_on_the_charge_turn() -> Result<()> {
    cost(Opponent, FLY, PRESSURE, 1)
}

#[test]
fn opponent_dig_pays_one_pp_on_the_charge_turn() -> Result<()> {
    cost(Opponent, DIG, INSOMNIA, 2)
}

#[test]
fn opponent_dig_pays_pressure_once_on_the_charge_turn() -> Result<()> {
    cost(Opponent, DIG, PRESSURE, 1)
}

#[test]
fn opponent_solar_beam_pays_one_pp_on_the_charge_turn() -> Result<()> {
    cost(Opponent, SOLAR_BEAM, INSOMNIA, 2)
}

#[test]
fn opponent_solar_beam_pays_pressure_once_on_the_charge_turn() -> Result<()> {
    cost(Opponent, SOLAR_BEAM, PRESSURE, 1)
}

fn herb(side: Side, movement: Move, reply: Move) -> Result<()> {
    let mut b = prepare(side, movement, POWER_HERB, Status::Healthy, INSOMNIA)?;
    let t = play(&mut b, side, movement, reply)?;
    let user = t.after.active(side);
    assert_eq!(user.item, NO_ITEM);
    assert_eq!(user.pp(movement), 2);
    assert_eq!(t.hits.len(), usize::from(reply != PROTECT));
    free(&b, side)
}

#[test]
fn player_power_herb_skips_the_fly_charge() -> Result<()> {
    herb(Player, FLY, SPLASH)
}

#[test]
fn player_protect_stops_fly_after_power_herb_use() -> Result<()> {
    herb(Player, FLY, PROTECT)
}

#[test]
fn player_power_herb_skips_the_dig_charge() -> Result<()> {
    herb(Player, DIG, SPLASH)
}

#[test]
fn player_protect_stops_dig_after_power_herb_use() -> Result<()> {
    herb(Player, DIG, PROTECT)
}

#[test]
fn player_power_herb_skips_the_solar_beam_charge() -> Result<()> {
    herb(Player, SOLAR_BEAM, SPLASH)
}

#[test]
fn player_protect_stops_solar_beam_after_power_herb_use() -> Result<()> {
    herb(Player, SOLAR_BEAM, PROTECT)
}

#[test]
fn opponent_power_herb_skips_the_fly_charge() -> Result<()> {
    herb(Opponent, FLY, SPLASH)
}

#[test]
fn opponent_protect_stops_fly_after_power_herb_use() -> Result<()> {
    herb(Opponent, FLY, PROTECT)
}

#[test]
fn opponent_power_herb_skips_the_dig_charge() -> Result<()> {
    herb(Opponent, DIG, SPLASH)
}

#[test]
fn opponent_protect_stops_dig_after_power_herb_use() -> Result<()> {
    herb(Opponent, DIG, PROTECT)
}

#[test]
fn opponent_power_herb_skips_the_solar_beam_charge() -> Result<()> {
    herb(Opponent, SOLAR_BEAM, SPLASH)
}

#[test]
fn opponent_protect_stops_solar_beam_after_power_herb_use() -> Result<()> {
    herb(Opponent, SOLAR_BEAM, PROTECT)
}

fn protect(side: Side, movement: Move, first: Move, second: Move) -> Result<()> {
    let mut b = prepare(side, movement, NO_ITEM, Status::Healthy, INSOMNIA)?;
    let t = play(&mut b, side, movement, first)?;
    assert!(t.hits.is_empty());
    check_lock(&b, side, movement)?;
    let t = play(&mut b, side, Continue, second)?;
    assert_eq!(t.hits.len(), usize::from(second != PROTECT));
    free(&b, side)
}

#[test]
fn player_protect_during_the_charge_cannot_stop_fly() -> Result<()> {
    protect(Player, FLY, PROTECT, SPLASH)
}

#[test]
fn player_protect_on_the_second_turn_stops_fly() -> Result<()> {
    protect(Player, FLY, SPLASH, PROTECT)
}

#[test]
fn player_protect_during_the_charge_cannot_stop_dig() -> Result<()> {
    protect(Player, DIG, PROTECT, SPLASH)
}

#[test]
fn player_protect_on_the_second_turn_stops_dig() -> Result<()> {
    protect(Player, DIG, SPLASH, PROTECT)
}

#[test]
fn player_protect_during_the_charge_cannot_stop_solar_beam() -> Result<()> {
    protect(Player, SOLAR_BEAM, PROTECT, SPLASH)
}

#[test]
fn player_protect_on_the_second_turn_stops_solar_beam() -> Result<()> {
    protect(Player, SOLAR_BEAM, SPLASH, PROTECT)
}

#[test]
fn opponent_protect_during_the_charge_cannot_stop_fly() -> Result<()> {
    protect(Opponent, FLY, PROTECT, SPLASH)
}

#[test]
fn opponent_protect_on_the_second_turn_stops_fly() -> Result<()> {
    protect(Opponent, FLY, SPLASH, PROTECT)
}

#[test]
fn opponent_protect_during_the_charge_cannot_stop_dig() -> Result<()> {
    protect(Opponent, DIG, PROTECT, SPLASH)
}

#[test]
fn opponent_protect_on_the_second_turn_stops_dig() -> Result<()> {
    protect(Opponent, DIG, SPLASH, PROTECT)
}

#[test]
fn opponent_protect_during_the_charge_cannot_stop_solar_beam() -> Result<()> {
    protect(Opponent, SOLAR_BEAM, PROTECT, SPLASH)
}

#[test]
fn opponent_protect_on_the_second_turn_stops_solar_beam() -> Result<()> {
    protect(Opponent, SOLAR_BEAM, SPLASH, PROTECT)
}

fn interrupt(side: Side, movement: Move, roll: u8, hits: usize) -> Result<()> {
    let mut b = prepare(side, movement, NO_ITEM, Status::Paralysis, INSOMNIA)?;
    b.rolls([64]);
    play(&mut b, side, movement, SPLASH)?;
    check_lock(&b, side, movement)?;
    b.rolls([roll]);
    let t = play(&mut b, side, Continue, SPLASH)?;
    assert_eq!(t.hits.len(), hits);
    assert_eq!(t.after.active(side).pp(movement), 2);
    free(&b, side)
}

#[test]
fn player_full_paralysis_interrupts_fly_on_the_second_turn() -> Result<()> {
    interrupt(Player, FLY, 63, 0)
}

#[test]
fn player_paralysis_can_permit_fly_on_both_turns() -> Result<()> {
    interrupt(Player, FLY, 64, 1)
}

#[test]
fn player_full_paralysis_interrupts_dig_on_the_second_turn() -> Result<()> {
    interrupt(Player, DIG, 63, 0)
}

#[test]
fn player_paralysis_can_permit_dig_on_both_turns() -> Result<()> {
    interrupt(Player, DIG, 64, 1)
}

#[test]
fn player_full_paralysis_interrupts_solar_beam_on_the_second_turn() -> Result<()> {
    interrupt(Player, SOLAR_BEAM, 63, 0)
}

#[test]
fn player_paralysis_can_permit_solar_beam_on_both_turns() -> Result<()> {
    interrupt(Player, SOLAR_BEAM, 64, 1)
}

#[test]
fn opponent_full_paralysis_interrupts_fly_on_the_second_turn() -> Result<()> {
    interrupt(Opponent, FLY, 63, 0)
}

#[test]
fn opponent_paralysis_can_permit_fly_on_both_turns() -> Result<()> {
    interrupt(Opponent, FLY, 64, 1)
}

#[test]
fn opponent_full_paralysis_interrupts_dig_on_the_second_turn() -> Result<()> {
    interrupt(Opponent, DIG, 63, 0)
}

#[test]
fn opponent_paralysis_can_permit_dig_on_both_turns() -> Result<()> {
    interrupt(Opponent, DIG, 64, 1)
}

#[test]
fn opponent_full_paralysis_interrupts_solar_beam_on_the_second_turn() -> Result<()> {
    interrupt(Opponent, SOLAR_BEAM, 63, 0)
}

#[test]
fn opponent_paralysis_can_permit_solar_beam_on_both_turns() -> Result<()> {
    interrupt(Opponent, SOLAR_BEAM, 64, 1)
}
