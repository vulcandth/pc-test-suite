use super::*;

// The positive Attack stage makes the result of Haze visible.
fn field(movement: Move, applied: fn(&Turn) -> bool, expected: bool) -> Result<()> {
    let mut b = Battle::builder(mon(EEVEE, [PROTECT]), mon(SNORLAX, [movement]))
        .stage(Player, Attack, 1)
        .start()?;
    let t = b.turn(PROTECT, movement)?;
    assert!(t.after_first.player.protected());
    assert_eq!(applied(&t), expected);
    Ok(())
}

macro_rules! effect {
    ($name:ident,$movement:expr,$applied:expr) => {
        mod $name {
            use super::*;
            #[test]
            fn protect_permits_this_effect() -> Result<()> {
                field($movement, $applied, true)
            }

            #[test]
            fn splash_does_not_give_this_effect() -> Result<()> {
                field(SPLASH, $applied, false)
            }
        }
    };
}

effect!(spikes, SPIKES, |t| t.after.player.spikes == 1);
effect!(toxic_spikes, TOXIC_SPIKES, |t| t.after.player.toxic_spikes
    == 1);
effect!(perish_song, PERISH_SONG, |t| t.after.player.perish_count
    == 3);
effect!(rain_dance, RAIN_DANCE, |t| t.after.weather == Weather::Rain);
effect!(sunny_day, SUNNY_DAY, |t| t.after.weather == Weather::Sun);
effect!(trick_room, TRICK_ROOM, |t| t.after.trick_room > 0);
effect!(reflect, REFLECT, |t| t.after.opponent.reflect > 0);
effect!(light_screen, LIGHT_SCREEN, |t| t
    .after
    .opponent
    .light_screen
    > 0);
effect!(safeguard, SAFEGUARD, |t| t.after.opponent.safeguard > 0);
effect!(swords_dance, SWORDS_DANCE, |t| t
    .after
    .opponent
    .stage(Attack)
    == 2);
effect!(substitute, SUBSTITUTE, |t| t
    .after
    .opponent
    .behind_substitute());
effect!(haze, HAZE, |t| t.after.player.stage(Attack) == 0);

fn curse(species: Species, damage: bool) -> Result<()> {
    let mut b = Battle::new(mon(EEVEE, [PROTECT]), mon(species, [CURSE]))?;
    let t = b.turn(PROTECT, CURSE)?;
    assert_eq!(
        t.before.player.hp - t.after.player.hp,
        if damage {
            t.before.player.max_hp / 4
        } else {
            0
        }
    );
    Ok(())
}

#[test]
fn curse_from_a_ghost_reaches_the_protected_target() -> Result<()> {
    curse(GASTLY, true)
}

#[test]
fn curse_from_a_normal_user_affects_only_the_user() -> Result<()> {
    curse(SNORLAX, false)
}

fn trap(movement: Move, ability: Ability, expected: bool) -> Result<()> {
    let mut b = Battle::new(
        [
            mon(EEVEE, [PROTECT]).ability(ability),
            mon(SNORLAX, [SPLASH]),
        ],
        mon(GASTLY, [movement]),
    )?;
    let t = b.turn(PROTECT, movement)?;
    assert!(t.after_first.player.protected());
    let result = b.check_action(Player, switch(2));
    if expected {
        assert!(result.unwrap_err().to_string().contains("trapped"));
    } else {
        result?;
    }
    Ok(())
}

#[test]
fn mean_look_reaches_the_protected_target() -> Result<()> {
    trap(MEAN_LOOK, ability::ADAPTABILITY, true)
}

#[test]
fn protect_alone_does_not_trap_the_user() -> Result<()> {
    trap(SPLASH, ability::ADAPTABILITY, false)
}

#[test]
fn run_away_permits_a_switch_after_mean_look() -> Result<()> {
    trap(MEAN_LOOK, ability::RUN_AWAY, false)
}

fn copy(movement: Move, expected: bool) -> Result<()> {
    let mut b = Battle::new(
        mon(EEVEE, [PROTECT]),
        mon(DITTO, [movement]).ability(ability::LIMBER),
    )?;
    let t = b.turn(PROTECT, movement)?;
    assert!(t.after_first.player.protected());
    assert_eq!(t.after.opponent.transformed(), expected);
    Ok(())
}

#[test]
fn transform_copies_the_protected_target() -> Result<()> {
    copy(TRANSFORM, true)
}

#[test]
fn ditto_without_transform_stays_the_same() -> Result<()> {
    copy(SPLASH, false)
}
