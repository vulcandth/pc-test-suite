use pc_test_suite::prelude::*;

fn lead() -> Mon {
    mon(MAGIKARP, [SPLASH]).hp(40)
}

fn setter() -> Mon {
    mon(MEW, [SPIKES, SPLASH, DRAGON_RAGE])
}

fn reserve(hp: u16) -> Mon {
    mon(EEVEE, [SPLASH]).hp(hp)
}

fn last(side: Side, hp: u16, expected: Outcome) -> Result<()> {
    let team = [lead(), reserve(hp)];
    let mut b = match side {
        Player => Battle::new(team, setter())?,
        Opponent => Battle::new(setter(), team)?,
    };
    match side {
        Player => {
            b.turn(SPLASH, SPIKES)?;
            b.turn(SPLASH, DRAGON_RAGE)?;
        }
        Opponent => {
            b.turn(SPIKES, SPLASH)?;
            b.turn(DRAGON_RAGE, SPLASH)?;
        }
    }
    assert_eq!(b.state().outcome, expected);
    assert_eq!(b.state().active(side).hp, hp - 16);
    Ok(())
}

#[test]
fn spikes_take_the_last_player_member() -> Result<()> {
    last(Player, 16, Outcome::Lost)
}

#[test]
fn the_last_player_member_keeps_one_hp() -> Result<()> {
    last(Player, 17, Outcome::InProgress)
}

#[test]
fn spikes_take_the_last_opponent_member() -> Result<()> {
    last(Opponent, 16, Outcome::Won)
}

#[test]
fn the_last_opponent_member_keeps_one_hp() -> Result<()> {
    last(Opponent, 17, Outcome::InProgress)
}

fn chain(held: Item) -> Result<Battle> {
    let mut b = Battle::new(
        [lead(), reserve(1).item(held), mon(SNORLAX, [SPLASH])],
        setter(),
    )?;
    b.turn(SPLASH, SPIKES)?;
    b.turn(SPLASH, DRAGON_RAGE)?;
    Ok(b)
}

#[test]
fn spikes_force_a_second_player_replacement() -> Result<()> {
    let b = chain(item::NO_ITEM)?;
    assert_eq!(b.player().slot, 3);
    b.messages().assert_order(&[
        "Magikarp fainted!",
        "Go! Eevee!",
        "hurt by spikes!",
        "Eevee fainted!",
        "Go! Snorlax!",
    ]);
    Ok(())
}

#[test]
fn heavy_boots_prevent_a_second_replacement() -> Result<()> {
    let b = chain(item::HEAVY_BOOTS)?;
    assert_eq!(b.player().slot, 2);
    b.messages().assert_absent("Eevee fainted!");
    Ok(())
}

#[test]
fn the_first_reserve_stays_fainted_in_the_party() -> Result<()> {
    let b = chain(item::NO_ITEM)?;
    assert!(b.party(Player, 2)?.fainted());
    Ok(())
}

#[test]
fn the_first_reserve_keeps_its_hp_with_boots() -> Result<()> {
    let b = chain(item::HEAVY_BOOTS)?;
    assert_eq!(b.party(Player, 2)?.hp, 1);
    Ok(())
}

#[test]
fn spikes_also_hit_the_second_replacement() -> Result<()> {
    let b = chain(item::NO_ITEM)?;
    assert_eq!(b.player().max_hp - b.player().hp, b.player().max_hp / 8);
    Ok(())
}

#[test]
fn spikes_cannot_hit_a_member_on_the_bench() -> Result<()> {
    let b = chain(item::HEAVY_BOOTS)?;
    let third = b.party(Player, 3)?;
    assert_eq!(third.hp, third.max_hp);
    Ok(())
}

fn weather(hp: u16) -> Result<Battle> {
    let mut b = Battle::new(
        [
            lead(),
            mon(VULPIX, [SPLASH]).hp(hp).ability(ability::DROUGHT),
            mon(SNORLAX, [SPLASH]),
        ],
        setter(),
    )?;
    b.turn(SPLASH, SPIKES)?;
    b.turn(SPLASH, DRAGON_RAGE)?;
    Ok(b)
}

#[test]
fn a_knockout_on_entry_prevents_drought() -> Result<()> {
    let b = weather(1)?;
    assert_eq!(b.state().weather, Weather::Clear);
    Ok(())
}

#[test]
fn a_survivor_starts_sun_after_spikes() -> Result<()> {
    let b = weather(40)?;
    assert_eq!(b.state().weather, Weather::Sun);
    Ok(())
}

#[test]
fn two_knockouts_give_two_wild_prompts() -> Result<()> {
    let mut b = Battle::wild([lead(), reserve(1), mon(SNORLAX, [SPLASH])], setter())?;
    b.turn(SPLASH, SPIKES)?;
    let t = b.use_next(2).use_next(3).turn(SPLASH, DRAGON_RAGE)?;
    t.messages.assert_order(&[
        "Use next Pokémon?",
        "Eevee fainted!",
        "Use next Pokémon?",
        "Go! Snorlax!",
    ]);
    assert_eq!(t.after.player.slot, 3);
    Ok(())
}

#[test]
fn the_second_wild_prompt_allows_escape() -> Result<()> {
    let mut b = Battle::wild([lead(), reserve(1), mon(SNORLAX, [SPLASH])], setter())?;
    b.turn(SPLASH, SPIKES)?;
    let t = b
        .use_next(2)
        .escape_on_faint()
        .escape_roll(0)
        .turn(SPLASH, DRAGON_RAGE)?;
    assert_eq!(t.after.outcome, Outcome::Escaped);
    t.messages.assert_order(&[
        "Use next Pokémon?",
        "Eevee fainted!",
        "Use next Pokémon?",
        "Got away safely!",
    ]);
    Ok(())
}
