use super::*;

fn contact(
    side: Side,
    setup: Move,
    species: Species,
    ability: Ability,
    spore: Option<u8>,
    expected: Status,
) -> Result<()> {
    let user = mon(EEVEE, [SPLASH, SAFEGUARD, TACKLE]).level(25);
    let mut b = battle(side, user, mon(species, [SPLASH]).ability(ability))?;
    play(&mut b, side, setup, SPLASH)?;
    if let Some(roll) = spore {
        b.roll_in(3, roll);
    }
    b.roll_in(10, 2);
    if matches!(expected, Status::Sleep(_)) {
        b.roll_in(3, 0);
    }
    let t = play(&mut b, side, TACKLE, SPLASH)?;
    assert_eq!(t.hits.len(), 1);
    assert_eq!(t.after.active(side).status, expected);
    Ok(())
}

fn returned(side: Side, setup: Move, attack: Move, target: Status, user: Status) -> Result<()> {
    let attacker = mon(MACHOP, [SPLASH, SAFEGUARD, attack]).ability(ability::NO_GUARD);
    let other = mon(ABRA, [SPLASH]).ability(ability::SYNCHRONIZE);
    let mut b = battle(side, attacker, other)?;
    play(&mut b, side, setup, SPLASH)?;
    let t = play(&mut b, side, attack, SPLASH)?;
    assert_eq!(t.after.active(side.other()).status, target);
    assert_eq!(t.after.active(side).status, user);
    Ok(())
}

fn touch(side: Side, setup: Move, expected: Status) -> Result<()> {
    let user = mon(EEVEE, [SPLASH, SAFEGUARD]);
    let mut b = battle(
        side,
        user,
        mon(GRIMER, [TACKLE]).ability(ability::POISON_TOUCH),
    )?;
    b.roll_in(10, 2);
    let t = play(&mut b, side, setup, TACKLE)?;
    assert_eq!(t.first, side);
    assert!(t.hits[0].damage() > 0);
    assert_eq!(t.after.active(side).status, expected);
    Ok(())
}

fn spikes(side: Side, setup: Move, layers: u8, expected: Status) -> Result<()> {
    let team = [mon(MEW, [SPLASH, SAFEGUARD]), mon(EEVEE, [SPLASH])];
    let mut b = battle(side, team, mon(SNORLAX, [SPLASH, TOXIC_SPIKES]))?;
    play(&mut b, side, setup, TOXIC_SPIKES)?;
    if layers == 2 {
        play(&mut b, side, SPLASH, TOXIC_SPIKES)?;
    }
    let t = play(&mut b, side, switch(2), SPLASH)?;
    assert_eq!(t.before.active(side).toxic_spikes, layers);
    assert_eq!(t.after.active(side).slot, 2);
    assert_eq!(t.after.active(side).status, expected);
    assert_eq!(
        t.after.active(side).toxic_spikes,
        layers,
        "Eevee cannot remove Toxic Spikes"
    );
    Ok(())
}

#[test]
fn player_safeguard_stops_flame_body() -> Result<()> {
    contact(
        Player,
        SAFEGUARD,
        MAGMAR,
        ability::FLAME_BODY,
        None,
        Status::Healthy,
    )
}

#[test]
fn player_flame_body_works_on_contact() -> Result<()> {
    contact(
        Player,
        SPLASH,
        MAGMAR,
        ability::FLAME_BODY,
        None,
        Status::Burn,
    )
}

#[test]
fn player_safeguard_stops_poison_point() -> Result<()> {
    contact(
        Player,
        SAFEGUARD,
        NIDORINO,
        ability::POISON_POINT,
        None,
        Status::Healthy,
    )
}

#[test]
fn player_poison_point_works_on_contact() -> Result<()> {
    contact(
        Player,
        SPLASH,
        NIDORINO,
        ability::POISON_POINT,
        None,
        Status::Poison,
    )
}

#[test]
fn player_safeguard_stops_static() -> Result<()> {
    contact(
        Player,
        SAFEGUARD,
        MAREEP,
        ability::STATIC,
        None,
        Status::Healthy,
    )
}

#[test]
fn player_static_works_on_contact() -> Result<()> {
    contact(
        Player,
        SPLASH,
        MAREEP,
        ability::STATIC,
        None,
        Status::Paralysis,
    )
}

#[test]
fn player_safeguard_stops_effect_spore_poison() -> Result<()> {
    contact(
        Player,
        SAFEGUARD,
        BULBASAUR,
        ability::EFFECT_SPORE,
        Some(0),
        Status::Healthy,
    )
}

#[test]
fn player_effect_spore_poison_works_on_contact() -> Result<()> {
    contact(
        Player,
        SPLASH,
        BULBASAUR,
        ability::EFFECT_SPORE,
        Some(0),
        Status::Poison,
    )
}

#[test]
fn player_safeguard_stops_effect_spore_paralysis() -> Result<()> {
    contact(
        Player,
        SAFEGUARD,
        BULBASAUR,
        ability::EFFECT_SPORE,
        Some(1),
        Status::Healthy,
    )
}

#[test]
fn player_effect_spore_paralysis_works_on_contact() -> Result<()> {
    contact(
        Player,
        SPLASH,
        BULBASAUR,
        ability::EFFECT_SPORE,
        Some(1),
        Status::Paralysis,
    )
}

#[test]
fn player_safeguard_stops_effect_spore_sleep() -> Result<()> {
    contact(
        Player,
        SAFEGUARD,
        BULBASAUR,
        ability::EFFECT_SPORE,
        Some(2),
        Status::Healthy,
    )
}

#[test]
fn player_effect_spore_sleep_works_on_contact() -> Result<()> {
    contact(
        Player,
        SPLASH,
        BULBASAUR,
        ability::EFFECT_SPORE,
        Some(2),
        Status::Sleep(1),
    )
}

#[test]
fn player_safeguard_prevents_the_return_of_glare() -> Result<()> {
    returned(Player, SAFEGUARD, GLARE, Status::Paralysis, Status::Healthy)
}

#[test]
fn player_synchronize_returns_glare() -> Result<()> {
    returned(Player, SPLASH, GLARE, Status::Paralysis, Status::Paralysis)
}

#[test]
fn player_safeguard_prevents_the_return_of_will_o_wisp() -> Result<()> {
    returned(
        Player,
        SAFEGUARD,
        WILL_O_WISP,
        Status::Burn,
        Status::Healthy,
    )
}

#[test]
#[ignore = "The random check prevents Synchronize from returning the burn. See docs/regressions.md."]
fn player_synchronize_returns_will_o_wisp() -> Result<()> {
    returned(Player, SPLASH, WILL_O_WISP, Status::Burn, Status::Burn)
}

#[test]
fn player_safeguard_prevents_the_return_of_poisonpowder() -> Result<()> {
    returned(
        Player,
        SAFEGUARD,
        POISONPOWDER,
        Status::Poison,
        Status::Healthy,
    )
}

#[test]
fn player_synchronize_returns_poisonpowder() -> Result<()> {
    returned(Player, SPLASH, POISONPOWDER, Status::Poison, Status::Poison)
}

#[test]
fn player_safeguard_prevents_the_return_of_toxic() -> Result<()> {
    returned(Player, SAFEGUARD, TOXIC, Status::Toxic, Status::Healthy)
}

#[test]
#[ignore = "Synchronize fails the random check for contact abilities. See docs/regressions.md."]
fn player_synchronize_returns_toxic() -> Result<()> {
    returned(Player, SPLASH, TOXIC, Status::Toxic, Status::Toxic)
}

#[test]
fn player_safeguard_stops_poison_touch() -> Result<()> {
    touch(Player, SAFEGUARD, Status::Healthy)
}

#[test]
fn player_poison_touch_works_without_safeguard() -> Result<()> {
    touch(Player, SPLASH, Status::Poison)
}

#[test]
#[ignore = "The game reverses the type check for Toxic Spikes. See docs/regressions.md."]
fn player_safeguard_stops_one_layer_of_toxic_spikes() -> Result<()> {
    spikes(Player, SAFEGUARD, 1, Status::Healthy)
}

#[test]
#[ignore = "The game reverses the type check for Toxic Spikes. See docs/regressions.md."]
fn player_one_layer_can_poison_the_reserve() -> Result<()> {
    spikes(Player, SPLASH, 1, Status::Poison)
}

#[test]
#[ignore = "The game reverses the type check for Toxic Spikes. See docs/regressions.md."]
fn player_safeguard_stops_two_layers_of_toxic_spikes() -> Result<()> {
    spikes(Player, SAFEGUARD, 2, Status::Healthy)
}

#[test]
#[ignore = "The game reverses the type check for Toxic Spikes. See docs/regressions.md."]
fn player_two_layers_can_badly_poison_the_reserve() -> Result<()> {
    spikes(Player, SPLASH, 2, Status::Toxic)
}

#[test]
fn opponent_safeguard_stops_flame_body() -> Result<()> {
    contact(
        Opponent,
        SAFEGUARD,
        MAGMAR,
        ability::FLAME_BODY,
        None,
        Status::Healthy,
    )
}

#[test]
fn opponent_flame_body_works_on_contact() -> Result<()> {
    contact(
        Opponent,
        SPLASH,
        MAGMAR,
        ability::FLAME_BODY,
        None,
        Status::Burn,
    )
}

#[test]
fn opponent_safeguard_stops_poison_point() -> Result<()> {
    contact(
        Opponent,
        SAFEGUARD,
        NIDORINO,
        ability::POISON_POINT,
        None,
        Status::Healthy,
    )
}

#[test]
fn opponent_poison_point_works_on_contact() -> Result<()> {
    contact(
        Opponent,
        SPLASH,
        NIDORINO,
        ability::POISON_POINT,
        None,
        Status::Poison,
    )
}

#[test]
fn opponent_safeguard_stops_static() -> Result<()> {
    contact(
        Opponent,
        SAFEGUARD,
        MAREEP,
        ability::STATIC,
        None,
        Status::Healthy,
    )
}

#[test]
fn opponent_static_works_on_contact() -> Result<()> {
    contact(
        Opponent,
        SPLASH,
        MAREEP,
        ability::STATIC,
        None,
        Status::Paralysis,
    )
}

#[test]
fn opponent_safeguard_stops_effect_spore_poison() -> Result<()> {
    contact(
        Opponent,
        SAFEGUARD,
        BULBASAUR,
        ability::EFFECT_SPORE,
        Some(0),
        Status::Healthy,
    )
}

#[test]
fn opponent_effect_spore_poison_works_on_contact() -> Result<()> {
    contact(
        Opponent,
        SPLASH,
        BULBASAUR,
        ability::EFFECT_SPORE,
        Some(0),
        Status::Poison,
    )
}

#[test]
fn opponent_safeguard_stops_effect_spore_paralysis() -> Result<()> {
    contact(
        Opponent,
        SAFEGUARD,
        BULBASAUR,
        ability::EFFECT_SPORE,
        Some(1),
        Status::Healthy,
    )
}

#[test]
fn opponent_effect_spore_paralysis_works_on_contact() -> Result<()> {
    contact(
        Opponent,
        SPLASH,
        BULBASAUR,
        ability::EFFECT_SPORE,
        Some(1),
        Status::Paralysis,
    )
}

#[test]
fn opponent_safeguard_stops_effect_spore_sleep() -> Result<()> {
    contact(
        Opponent,
        SAFEGUARD,
        BULBASAUR,
        ability::EFFECT_SPORE,
        Some(2),
        Status::Healthy,
    )
}

#[test]
fn opponent_effect_spore_sleep_works_on_contact() -> Result<()> {
    contact(
        Opponent,
        SPLASH,
        BULBASAUR,
        ability::EFFECT_SPORE,
        Some(2),
        Status::Sleep(1),
    )
}

#[test]
fn opponent_safeguard_prevents_the_return_of_glare() -> Result<()> {
    returned(
        Opponent,
        SAFEGUARD,
        GLARE,
        Status::Paralysis,
        Status::Healthy,
    )
}

#[test]
fn opponent_synchronize_returns_glare() -> Result<()> {
    returned(
        Opponent,
        SPLASH,
        GLARE,
        Status::Paralysis,
        Status::Paralysis,
    )
}

#[test]
fn opponent_safeguard_prevents_the_return_of_will_o_wisp() -> Result<()> {
    returned(
        Opponent,
        SAFEGUARD,
        WILL_O_WISP,
        Status::Burn,
        Status::Healthy,
    )
}

#[test]
#[ignore = "Synchronize fails the random check for contact abilities. See docs/regressions.md."]
fn opponent_synchronize_returns_will_o_wisp() -> Result<()> {
    returned(Opponent, SPLASH, WILL_O_WISP, Status::Burn, Status::Burn)
}

#[test]
fn opponent_safeguard_prevents_the_return_of_poisonpowder() -> Result<()> {
    returned(
        Opponent,
        SAFEGUARD,
        POISONPOWDER,
        Status::Poison,
        Status::Healthy,
    )
}

#[test]
fn opponent_synchronize_returns_poisonpowder() -> Result<()> {
    returned(
        Opponent,
        SPLASH,
        POISONPOWDER,
        Status::Poison,
        Status::Poison,
    )
}

#[test]
fn opponent_safeguard_prevents_the_return_of_toxic() -> Result<()> {
    returned(Opponent, SAFEGUARD, TOXIC, Status::Toxic, Status::Healthy)
}

#[test]
#[ignore = "Synchronize fails the random check for contact abilities. See docs/regressions.md."]
fn opponent_synchronize_returns_toxic() -> Result<()> {
    returned(Opponent, SPLASH, TOXIC, Status::Toxic, Status::Toxic)
}

#[test]
fn opponent_safeguard_stops_poison_touch() -> Result<()> {
    touch(Opponent, SAFEGUARD, Status::Healthy)
}

#[test]
fn opponent_poison_touch_works_without_safeguard() -> Result<()> {
    touch(Opponent, SPLASH, Status::Poison)
}

#[test]
#[ignore = "The game reverses the type check for Toxic Spikes. See docs/regressions.md."]
fn opponent_safeguard_stops_one_layer_of_toxic_spikes() -> Result<()> {
    spikes(Opponent, SAFEGUARD, 1, Status::Healthy)
}

#[test]
#[ignore = "The game reverses the type check for Toxic Spikes. See docs/regressions.md."]
fn opponent_one_layer_can_poison_the_reserve() -> Result<()> {
    spikes(Opponent, SPLASH, 1, Status::Poison)
}

#[test]
#[ignore = "The game reverses the type check for Toxic Spikes. See docs/regressions.md."]
fn opponent_safeguard_stops_two_layers_of_toxic_spikes() -> Result<()> {
    spikes(Opponent, SAFEGUARD, 2, Status::Healthy)
}

#[test]
#[ignore = "The game reverses the type check for Toxic Spikes. See docs/regressions.md."]
fn opponent_two_layers_can_badly_poison_the_reserve() -> Result<()> {
    spikes(Opponent, SPLASH, 2, Status::Toxic)
}
