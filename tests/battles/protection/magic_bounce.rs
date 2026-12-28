use crate::support::sides::{battle, both_sides, play};
use ability::{MAGIC_BOUNCE, SYNCHRONIZE};
use pc_test_suite::prelude::*;

fn turn(side: Side, ability: Ability, action: Move, movement: Move) -> Result<Battle> {
    let target = mon(ESPEON, [FLY, PROTECT, SPLASH]).ability(ability);
    // A small PP count also bounds the repeated uses in issue 1763.
    let user = mon(EEVEE, [movement]).pp(movement, 3);
    let mut b = battle(side, target, user)?;
    let t = play(&mut b, side, action, movement)?;
    assert_eq!(t.first, side);
    let target = t.after_first.active(side);
    if action == FLY {
        assert!(target.airborne());
    }
    if action == PROTECT {
        assert!(target.protected());
    }
    Ok(b)
}

fn activation(side: Side, action: Move, movement: Move, expected: bool) -> Result<()> {
    let b = turn(side, MAGIC_BOUNCE, action, movement)?;
    assert_eq!(b.messages().contains("Magic Bounce"), expected);
    Ok(())
}

fn layers(side: Side, ability: Ability, action: Move, expected: (u8, u8)) -> Result<()> {
    let b = turn(side, ability, action, SPIKES)?;
    let layers = |s| b.state().active(s).spikes;
    assert_eq!((layers(side), layers(side.other())), expected);
    Ok(())
}

fn growl(side: Side, ability: Ability, action: Move, expected: (i8, i8)) -> Result<()> {
    let b = turn(side, ability, action, GROWL)?;
    let attack = |s| b.state().active(s).stage(Attack);
    assert_eq!((attack(side), attack(side.other())), expected);
    Ok(())
}

both_sides!(
    fly_prevents_the_magic_bounce_message_for_growl,
    activation(FLY, GROWL, false)
);

both_sides!(
    fly_prevents_the_magic_bounce_message_for_spikes,
    activation(FLY, SPIKES, false)
);

both_sides!(
    protect_prevents_the_magic_bounce_message_for_growl,
    activation(PROTECT, GROWL, false)
);

both_sides!(
    protect_allows_the_magic_bounce_message_for_spikes,
    activation(PROTECT, SPIKES, true)
);

both_sides!(
    splash_allows_the_magic_bounce_message_for_growl,
    activation(SPLASH, GROWL, true)
);

both_sides!(
    splash_allows_the_magic_bounce_message_for_spikes,
    activation(SPLASH, SPIKES, true)
);

both_sides!(
    fly_allows_spikes_on_the_targets_side,
    layers(MAGIC_BOUNCE, FLY, (1, 0))
);

#[test]
#[ignore = "Magic Bounce repeats Spikes without a layer. See docs/regressions.md."]
fn player_protect_still_reflects_spikes() -> Result<()> {
    layers(Player, MAGIC_BOUNCE, PROTECT, (0, 1))
}

#[test]
#[ignore = "Magic Bounce repeats Spikes without a layer. See docs/regressions.md."]
fn opponent_protect_still_reflects_spikes() -> Result<()> {
    layers(Opponent, MAGIC_BOUNCE, PROTECT, (0, 1))
}

#[test]
#[ignore = "Magic Bounce repeats Spikes without a layer. See docs/regressions.md."]
fn player_splash_still_reflects_spikes() -> Result<()> {
    layers(Player, MAGIC_BOUNCE, SPLASH, (0, 1))
}

#[test]
#[ignore = "Magic Bounce repeats Spikes without a layer. See docs/regressions.md."]
fn opponent_splash_still_reflects_spikes() -> Result<()> {
    layers(Opponent, MAGIC_BOUNCE, SPLASH, (0, 1))
}

both_sides!(
    protect_allows_spikes_without_magic_bounce,
    layers(SYNCHRONIZE, PROTECT, (1, 0))
);

both_sides!(
    fly_prevents_growl_on_both_sides,
    growl(MAGIC_BOUNCE, FLY, (0, 0))
);

both_sides!(
    protect_prevents_growl_on_both_sides,
    growl(MAGIC_BOUNCE, PROTECT, (0, 0))
);

both_sides!(
    splash_allows_growl_without_magic_bounce,
    growl(SYNCHRONIZE, SPLASH, (-1, 0))
);
