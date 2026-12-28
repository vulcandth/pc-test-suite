use super::*;

// Koffing prevents the other ability on entry. Its last HP can start the new weather.
fn faint(side: Side, setup: Move, entry: Move, hp: u16) -> Result<()> {
    let user = mon(KOFFING, [setup])
        .ability(ability::NEUTRALIZING_GAS)
        .hp(hp);
    let mut b = battle(side, [user, mon(EEVEE, [SPLASH])], setter(entry))?;
    assert_eq!(b.state().weather, Weather::Clear);
    let t = play(&mut b, side, setup, SPLASH)?;
    assert_eq!(t.before_residual.weather, weather(setup));
    let after = t.after.active(side);
    if hp == 1 {
        assert_eq!(b.party(side, 1)?.hp, 0);
        assert_eq!(after.slot, 2);
        assert_eq!(after.hp, after.max_hp);
        assert_eq!(t.after.weather, weather(entry));
    } else {
        assert_eq!(after.slot, 1);
        assert_eq!(after.hp, hp - after.max_hp / 16);
        assert_eq!(t.after.weather, weather(setup));
    }
    let losses = t
        .messages
        .as_slice()
        .iter()
        .filter(|s| s.contains("Koffing is buffeted"))
        .count();
    assert_eq!(losses, 1);
    Ok(())
}

fn last_member(side: Side, setup: Move, hp: u16, result: Outcome) -> Result<()> {
    let user = mon(EEVEE, [setup]).hp(hp);
    let mut b = battle(
        side,
        user,
        mon(MAMOSWINE, [SPLASH]).ability(ability::OBLIVIOUS),
    )?;
    let t = play(&mut b, side, setup, SPLASH)?;
    assert_eq!(t.before_residual.active(side).max_hp / 16, 8);
    assert_eq!(t.after.outcome, result);
    if result == Outcome::InProgress {
        assert_eq!(t.after.active(side).hp, 1);
    }
    Ok(())
}

fn change(side: Side, first: Move, last: Move, message: &str) -> Result<()> {
    let user = mon(MEW, [first]);
    let other = mon(SNORLAX, [last]).item(item::SAFE_GOGGLES);
    let mut b = battle(side, user, other)?;
    let t = play(&mut b, side, first, last)?;
    let subject = t.after.active(side);
    assert_eq!(t.after_first.weather, weather(first));
    assert_eq!(t.before_residual.weather, weather(last));
    let amount = if message.is_empty() {
        0
    } else {
        subject.max_hp / 16
    };
    assert_eq!(subject.max_hp - subject.hp, amount);
    let losses: Vec<_> = t
        .messages
        .as_slice()
        .iter()
        .filter(|s| s.contains("buffeted"))
        .collect();
    assert_eq!(losses.len(), usize::from(!message.is_empty()));
    if let Some(damage) = losses.first() {
        assert!(damage.contains(message), "{damage}");
    }
    Ok(())
}

#[test]
fn player_sand_knocks_out_koffing_and_starts_hail() -> Result<()> {
    faint(Player, SANDSTORM, HAIL, 1)
}

#[test]
fn player_sand_continues_when_koffing_survives() -> Result<()> {
    faint(Player, SANDSTORM, HAIL, 20)
}

#[test]
fn player_hail_replaces_sand_before_damage() -> Result<()> {
    change(Player, SANDSTORM, HAIL, "the hail!")
}

#[test]
fn player_sun_replaces_sand_before_damage() -> Result<()> {
    change(Player, SANDSTORM, SUNNY_DAY, "")
}

#[test]
fn player_rain_replaces_sand_before_damage() -> Result<()> {
    change(Player, SANDSTORM, RAIN_DANCE, "")
}

#[test]
fn player_sand_leaves_one_hp_above_the_threshold() -> Result<()> {
    last_member(Player, SANDSTORM, 9, Outcome::InProgress)
}

#[test]
fn player_hail_knocks_out_koffing_and_starts_sand() -> Result<()> {
    faint(Player, HAIL, SANDSTORM, 1)
}

#[test]
fn player_hail_continues_when_koffing_survives() -> Result<()> {
    faint(Player, HAIL, SANDSTORM, 20)
}

#[test]
fn player_sand_replaces_hail_before_damage() -> Result<()> {
    change(Player, HAIL, SANDSTORM, "the sandstorm!")
}

#[test]
fn player_sun_replaces_hail_before_damage() -> Result<()> {
    change(Player, HAIL, SUNNY_DAY, "")
}

#[test]
fn player_rain_replaces_hail_before_damage() -> Result<()> {
    change(Player, HAIL, RAIN_DANCE, "")
}

#[test]
fn player_hail_leaves_one_hp_above_the_threshold() -> Result<()> {
    last_member(Player, HAIL, 9, Outcome::InProgress)
}

#[test]
fn opponent_sand_knocks_out_koffing_and_starts_hail() -> Result<()> {
    faint(Opponent, SANDSTORM, HAIL, 1)
}

#[test]
fn opponent_sand_continues_when_koffing_survives() -> Result<()> {
    faint(Opponent, SANDSTORM, HAIL, 20)
}

#[test]
fn opponent_hail_replaces_sand_before_damage() -> Result<()> {
    change(Opponent, SANDSTORM, HAIL, "the hail!")
}

#[test]
fn opponent_sun_replaces_sand_before_damage() -> Result<()> {
    change(Opponent, SANDSTORM, SUNNY_DAY, "")
}

#[test]
fn opponent_rain_replaces_sand_before_damage() -> Result<()> {
    change(Opponent, SANDSTORM, RAIN_DANCE, "")
}

#[test]
fn opponent_sand_leaves_one_hp_above_the_threshold() -> Result<()> {
    last_member(Opponent, SANDSTORM, 9, Outcome::InProgress)
}

#[test]
fn opponent_hail_knocks_out_koffing_and_starts_sand() -> Result<()> {
    faint(Opponent, HAIL, SANDSTORM, 1)
}

#[test]
fn opponent_hail_continues_when_koffing_survives() -> Result<()> {
    faint(Opponent, HAIL, SANDSTORM, 20)
}

#[test]
fn opponent_sand_replaces_hail_before_damage() -> Result<()> {
    change(Opponent, HAIL, SANDSTORM, "the sandstorm!")
}

#[test]
fn opponent_sun_replaces_hail_before_damage() -> Result<()> {
    change(Opponent, HAIL, SUNNY_DAY, "")
}

#[test]
fn opponent_rain_replaces_hail_before_damage() -> Result<()> {
    change(Opponent, HAIL, RAIN_DANCE, "")
}

#[test]
fn opponent_hail_leaves_one_hp_above_the_threshold() -> Result<()> {
    last_member(Opponent, HAIL, 9, Outcome::InProgress)
}

#[test]
fn player_sand_ends_the_battle_at_the_threshold() -> Result<()> {
    last_member(Player, SANDSTORM, 8, Outcome::Lost)
}

#[test]
fn player_hail_ends_the_battle_at_the_threshold() -> Result<()> {
    last_member(Player, HAIL, 8, Outcome::Lost)
}

#[test]
fn opponent_sand_ends_the_battle_at_the_threshold() -> Result<()> {
    last_member(Opponent, SANDSTORM, 8, Outcome::Won)
}

#[test]
fn opponent_hail_ends_the_battle_at_the_threshold() -> Result<()> {
    last_member(Opponent, HAIL, 8, Outcome::Won)
}
