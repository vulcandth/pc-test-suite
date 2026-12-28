use super::*;
use Status::{Burn, Healthy, Paralysis, Sleep, Toxic};
use ability::{CLOUD_NINE, DAMP, LEAF_GUARD, OVERGROW};

fn incoming(
    side: Side,
    setup: Move,
    ability: Ability,
    other: Ability,
    attack: Move,
    expected: Status,
) -> Result<()> {
    let user = observer(CHIKORITA, setup).ability(ability);
    let mut b = builder(side, user, mon(GOLDUCK, [SPLASH, attack]).ability(other))
        .stage(side, Speed, 2)
        .start()?;
    play(&mut b, side, setup, SPLASH)?;
    b.accuracy_roll(side.other(), 0);
    if matches!(expected, Sleep(_)) {
        b.roll_in(3, 0);
    }
    let t = play(&mut b, side, SPLASH, attack)?;
    assert_eq!(t.first, side);
    assert_eq!(t.before.weather, weather(setup));
    assert_eq!(t.after.active(side).status, expected);
    Ok(())
}

fn orb(side: Side, setup: Move, ability: Ability, held: Item, expected: Status) -> Result<()> {
    let user = mon(CHIKORITA, [setup]).ability(ability).item(held);
    let mut b = battle(side, user, mon(MAGIKARP, [SPLASH]))?;
    let t = play(&mut b, side, setup, SPLASH)?;
    assert_eq!(t.before_residual.active(side).status, Healthy);
    assert_eq!(t.after.active(side).status, expected);
    Ok(())
}

fn rest(side: Side, setup: Move, ability: Ability, other: Ability, expected: Status) -> Result<()> {
    let user = mon(CHIKORITA, [SPLASH, REST])
        .ability(ability)
        .hp(40)
        .status(Burn);
    let mut b = battle(side, user, observer(GOLDUCK, setup).ability(other))?;
    play(&mut b, side, SPLASH, setup)?;
    let t = play(&mut b, side, REST, SPLASH)?;
    assert_eq!(t.before.active(side).status, Burn);
    let owner = t.after.active(side);
    assert_eq!(owner.status, expected);
    assert_eq!(owner.hp == owner.max_hp, expected != Burn);
    Ok(())
}

#[test]
fn player_sun_stops_sing() -> Result<()> {
    incoming(Player, SUNNY_DAY, LEAF_GUARD, DAMP, SING, Healthy)
}

#[test]
fn player_rain_permits_sing() -> Result<()> {
    incoming(Player, RAIN_DANCE, LEAF_GUARD, DAMP, SING, Sleep(2))
}

#[test]
fn player_overgrow_permits_sing_in_sun() -> Result<()> {
    incoming(Player, SUNNY_DAY, OVERGROW, DAMP, SING, Sleep(2))
}

#[test]
fn player_cloud_nine_permits_sing_in_sun() -> Result<()> {
    incoming(Player, SUNNY_DAY, LEAF_GUARD, CLOUD_NINE, SING, Sleep(2))
}

#[test]
fn player_sun_stops_glare() -> Result<()> {
    incoming(Player, SUNNY_DAY, LEAF_GUARD, DAMP, GLARE, Healthy)
}

#[test]
fn player_rain_permits_glare() -> Result<()> {
    incoming(Player, RAIN_DANCE, LEAF_GUARD, DAMP, GLARE, Paralysis)
}

#[test]
fn player_overgrow_permits_glare_in_sun() -> Result<()> {
    incoming(Player, SUNNY_DAY, OVERGROW, DAMP, GLARE, Paralysis)
}

#[test]
fn player_cloud_nine_permits_glare_in_sun() -> Result<()> {
    incoming(Player, SUNNY_DAY, LEAF_GUARD, CLOUD_NINE, GLARE, Paralysis)
}

#[test]
fn player_sun_stops_will_o_wisp() -> Result<()> {
    incoming(Player, SUNNY_DAY, LEAF_GUARD, DAMP, WILL_O_WISP, Healthy)
}

#[test]
fn player_rain_permits_will_o_wisp() -> Result<()> {
    incoming(Player, RAIN_DANCE, LEAF_GUARD, DAMP, WILL_O_WISP, Burn)
}

#[test]
fn player_overgrow_permits_will_o_wisp_in_sun() -> Result<()> {
    incoming(Player, SUNNY_DAY, OVERGROW, DAMP, WILL_O_WISP, Burn)
}

#[test]
fn player_cloud_nine_permits_will_o_wisp_in_sun() -> Result<()> {
    incoming(Player, SUNNY_DAY, LEAF_GUARD, CLOUD_NINE, WILL_O_WISP, Burn)
}

#[test]
fn player_sun_stops_toxic() -> Result<()> {
    incoming(Player, SUNNY_DAY, LEAF_GUARD, DAMP, TOXIC, Healthy)
}

#[test]
fn player_rain_permits_toxic() -> Result<()> {
    incoming(Player, RAIN_DANCE, LEAF_GUARD, DAMP, TOXIC, Toxic)
}

#[test]
fn player_overgrow_permits_toxic_in_sun() -> Result<()> {
    incoming(Player, SUNNY_DAY, OVERGROW, DAMP, TOXIC, Toxic)
}

#[test]
fn player_cloud_nine_permits_toxic_in_sun() -> Result<()> {
    incoming(Player, SUNNY_DAY, LEAF_GUARD, CLOUD_NINE, TOXIC, Toxic)
}

#[test]
fn player_sun_stops_flame_orb() -> Result<()> {
    orb(Player, SUNNY_DAY, LEAF_GUARD, item::FLAME_ORB, Healthy)
}

#[test]
fn player_rain_permits_flame_orb() -> Result<()> {
    orb(Player, RAIN_DANCE, LEAF_GUARD, item::FLAME_ORB, Burn)
}

#[test]
fn player_overgrow_permits_flame_orb_in_sun() -> Result<()> {
    orb(Player, SUNNY_DAY, OVERGROW, item::FLAME_ORB, Burn)
}

#[test]
fn player_sun_stops_toxic_orb() -> Result<()> {
    orb(Player, SUNNY_DAY, LEAF_GUARD, item::TOXIC_ORB, Healthy)
}

#[test]
fn player_rain_permits_toxic_orb() -> Result<()> {
    orb(Player, RAIN_DANCE, LEAF_GUARD, item::TOXIC_ORB, Toxic)
}

#[test]
fn player_overgrow_permits_toxic_orb_in_sun() -> Result<()> {
    orb(Player, SUNNY_DAY, OVERGROW, item::TOXIC_ORB, Toxic)
}

#[test]
fn player_sun_blocks_rest_and_keeps_the_burn() -> Result<()> {
    rest(Player, SUNNY_DAY, LEAF_GUARD, DAMP, Burn)
}

#[test]
fn player_rain_permits_rest() -> Result<()> {
    rest(Player, RAIN_DANCE, LEAF_GUARD, DAMP, Sleep(3))
}

#[test]
fn player_overgrow_permits_rest_in_sun() -> Result<()> {
    rest(Player, SUNNY_DAY, OVERGROW, DAMP, Sleep(3))
}

#[test]
fn player_cloud_nine_permits_rest_in_sun() -> Result<()> {
    rest(Player, SUNNY_DAY, LEAF_GUARD, CLOUD_NINE, Sleep(3))
}

#[test]
fn opponent_sun_stops_sing() -> Result<()> {
    incoming(Opponent, SUNNY_DAY, LEAF_GUARD, DAMP, SING, Healthy)
}

#[test]
fn opponent_rain_permits_sing() -> Result<()> {
    incoming(Opponent, RAIN_DANCE, LEAF_GUARD, DAMP, SING, Sleep(2))
}

#[test]
fn opponent_overgrow_permits_sing_in_sun() -> Result<()> {
    incoming(Opponent, SUNNY_DAY, OVERGROW, DAMP, SING, Sleep(2))
}

#[test]
fn opponent_cloud_nine_permits_sing_in_sun() -> Result<()> {
    incoming(Opponent, SUNNY_DAY, LEAF_GUARD, CLOUD_NINE, SING, Sleep(2))
}

#[test]
fn opponent_sun_stops_glare() -> Result<()> {
    incoming(Opponent, SUNNY_DAY, LEAF_GUARD, DAMP, GLARE, Healthy)
}

#[test]
fn opponent_rain_permits_glare() -> Result<()> {
    incoming(Opponent, RAIN_DANCE, LEAF_GUARD, DAMP, GLARE, Paralysis)
}

#[test]
fn opponent_overgrow_permits_glare_in_sun() -> Result<()> {
    incoming(Opponent, SUNNY_DAY, OVERGROW, DAMP, GLARE, Paralysis)
}

#[test]
fn opponent_cloud_nine_permits_glare_in_sun() -> Result<()> {
    incoming(
        Opponent, SUNNY_DAY, LEAF_GUARD, CLOUD_NINE, GLARE, Paralysis,
    )
}

#[test]
fn opponent_sun_stops_will_o_wisp() -> Result<()> {
    incoming(Opponent, SUNNY_DAY, LEAF_GUARD, DAMP, WILL_O_WISP, Healthy)
}

#[test]
fn opponent_rain_permits_will_o_wisp() -> Result<()> {
    incoming(Opponent, RAIN_DANCE, LEAF_GUARD, DAMP, WILL_O_WISP, Burn)
}

#[test]
fn opponent_overgrow_permits_will_o_wisp_in_sun() -> Result<()> {
    incoming(Opponent, SUNNY_DAY, OVERGROW, DAMP, WILL_O_WISP, Burn)
}

#[test]
fn opponent_cloud_nine_permits_will_o_wisp_in_sun() -> Result<()> {
    incoming(
        Opponent,
        SUNNY_DAY,
        LEAF_GUARD,
        CLOUD_NINE,
        WILL_O_WISP,
        Burn,
    )
}

#[test]
fn opponent_sun_stops_toxic() -> Result<()> {
    incoming(Opponent, SUNNY_DAY, LEAF_GUARD, DAMP, TOXIC, Healthy)
}

#[test]
fn opponent_rain_permits_toxic() -> Result<()> {
    incoming(Opponent, RAIN_DANCE, LEAF_GUARD, DAMP, TOXIC, Toxic)
}

#[test]
fn opponent_overgrow_permits_toxic_in_sun() -> Result<()> {
    incoming(Opponent, SUNNY_DAY, OVERGROW, DAMP, TOXIC, Toxic)
}

#[test]
fn opponent_cloud_nine_permits_toxic_in_sun() -> Result<()> {
    incoming(Opponent, SUNNY_DAY, LEAF_GUARD, CLOUD_NINE, TOXIC, Toxic)
}

#[test]
fn opponent_sun_stops_flame_orb() -> Result<()> {
    orb(Opponent, SUNNY_DAY, LEAF_GUARD, item::FLAME_ORB, Healthy)
}

#[test]
fn opponent_rain_permits_flame_orb() -> Result<()> {
    orb(Opponent, RAIN_DANCE, LEAF_GUARD, item::FLAME_ORB, Burn)
}

#[test]
fn opponent_overgrow_permits_flame_orb_in_sun() -> Result<()> {
    orb(Opponent, SUNNY_DAY, OVERGROW, item::FLAME_ORB, Burn)
}

#[test]
fn opponent_sun_stops_toxic_orb() -> Result<()> {
    orb(Opponent, SUNNY_DAY, LEAF_GUARD, item::TOXIC_ORB, Healthy)
}

#[test]
fn opponent_rain_permits_toxic_orb() -> Result<()> {
    orb(Opponent, RAIN_DANCE, LEAF_GUARD, item::TOXIC_ORB, Toxic)
}

#[test]
fn opponent_overgrow_permits_toxic_orb_in_sun() -> Result<()> {
    orb(Opponent, SUNNY_DAY, OVERGROW, item::TOXIC_ORB, Toxic)
}

#[test]
fn opponent_sun_blocks_rest_and_keeps_the_burn() -> Result<()> {
    rest(Opponent, SUNNY_DAY, LEAF_GUARD, DAMP, Burn)
}

#[test]
fn opponent_rain_permits_rest() -> Result<()> {
    rest(Opponent, RAIN_DANCE, LEAF_GUARD, DAMP, Sleep(3))
}

#[test]
fn opponent_overgrow_permits_rest_in_sun() -> Result<()> {
    rest(Opponent, SUNNY_DAY, OVERGROW, DAMP, Sleep(3))
}

#[test]
fn opponent_cloud_nine_permits_rest_in_sun() -> Result<()> {
    rest(Opponent, SUNNY_DAY, LEAF_GUARD, CLOUD_NINE, Sleep(3))
}
