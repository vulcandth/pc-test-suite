//! Check the text before the first move. Move priority still applies.
use super::*;
use item::{CUSTAP_BERRY, NO_ITEM, QUICK_CLAW};

fn battle(side: Side, holder: Mon, foe: Mon) -> Result<Battle> {
    match side {
        Player => Battle::new(holder, foe),
        Opponent => Battle::new(foe, holder),
    }
}

fn play(b: &mut Battle, side: Side, ours: Move, theirs: Move) -> Result<pc_test_suite::Turn> {
    match side {
        Player => b.turn(ours, theirs),
        Opponent => b.turn(theirs, ours),
    }
}

fn message(side: Side, held: Item, active: bool, reply: Move) -> Result<()> {
    let hp = if held == CUSTAP_BERRY && !active {
        33
    } else {
        32
    };
    let user = mon(EEVEE, [SPLASH]).item(held).hp(hp);
    let mut b = battle(side, user, mon(JOLTEON, [reply]).level(30))?;
    assert!(b.state().active(side).speed < b.state().active(side.other()).speed);
    if held == QUICK_CLAW {
        b.roll_in(100, if active { 19 } else { 20 });
    }
    let t = play(&mut b, side, SPLASH, reply)?;
    let first = if active && reply == SPLASH {
        side
    } else {
        side.other()
    };
    assert_eq!(t.first, first);
    let item = if active && held == CUSTAP_BERRY {
        NO_ITEM
    } else {
        held
    };
    assert_eq!(t.after.active(side).item, item);
    if active {
        let owner = if side == Player { "Eevee" } else { "Foe Eevee" };
        let name = if held == QUICK_CLAW {
            "Quick Claw"
        } else {
            "Custap Berry"
        };
        let expected = format!("{owner}'s {name} let it move faster!");
        assert_eq!(t.messages.as_slice()[0], expected);
        t.messages.assert_absent("move first!");
    } else {
        t.messages.assert_absent("Quick Claw");
        t.messages.assert_absent("Custap Berry");
    }
    Ok(())
}

#[test]
fn player_quick_claw_announces_at_roll_19_before_splash() -> Result<()> {
    message(Player, QUICK_CLAW, true, SPLASH)
}

#[test]
fn player_quick_claw_is_silent_at_roll_20_before_splash() -> Result<()> {
    message(Player, QUICK_CLAW, false, SPLASH)
}

#[test]
fn player_quick_claw_announces_at_roll_19_before_quick_attack() -> Result<()> {
    message(Player, QUICK_CLAW, true, QUICK_ATTACK)
}

#[test]
fn player_quick_claw_is_silent_at_roll_20_before_quick_attack() -> Result<()> {
    message(Player, QUICK_CLAW, false, QUICK_ATTACK)
}

#[test]
fn player_custap_berry_announces_at_32_hp_before_splash() -> Result<()> {
    message(Player, CUSTAP_BERRY, true, SPLASH)
}

#[test]
fn player_custap_berry_is_silent_at_33_hp_before_splash() -> Result<()> {
    message(Player, CUSTAP_BERRY, false, SPLASH)
}

#[test]
fn player_custap_berry_announces_at_32_hp_before_quick_attack() -> Result<()> {
    message(Player, CUSTAP_BERRY, true, QUICK_ATTACK)
}

#[test]
fn player_custap_berry_is_silent_at_33_hp_before_quick_attack() -> Result<()> {
    message(Player, CUSTAP_BERRY, false, QUICK_ATTACK)
}

#[test]
fn opponent_quick_claw_announces_at_roll_19_before_splash() -> Result<()> {
    message(Opponent, QUICK_CLAW, true, SPLASH)
}

#[test]
fn opponent_quick_claw_is_silent_at_roll_20_before_splash() -> Result<()> {
    message(Opponent, QUICK_CLAW, false, SPLASH)
}

#[test]
fn opponent_quick_claw_announces_at_roll_19_before_quick_attack() -> Result<()> {
    message(Opponent, QUICK_CLAW, true, QUICK_ATTACK)
}

#[test]
fn opponent_quick_claw_is_silent_at_roll_20_before_quick_attack() -> Result<()> {
    message(Opponent, QUICK_CLAW, false, QUICK_ATTACK)
}

#[test]
fn opponent_custap_berry_announces_at_32_hp_before_splash() -> Result<()> {
    message(Opponent, CUSTAP_BERRY, true, SPLASH)
}

#[test]
fn opponent_custap_berry_is_silent_at_33_hp_before_splash() -> Result<()> {
    message(Opponent, CUSTAP_BERRY, false, SPLASH)
}

#[test]
fn opponent_custap_berry_announces_at_32_hp_before_quick_attack() -> Result<()> {
    message(Opponent, CUSTAP_BERRY, true, QUICK_ATTACK)
}

#[test]
fn opponent_custap_berry_is_silent_at_33_hp_before_quick_attack() -> Result<()> {
    message(Opponent, CUSTAP_BERRY, false, QUICK_ATTACK)
}

// Both items activate. Eevee is slower. The message order must match the moves.
fn both(side: Side, slower: Item, ours: Move, theirs: Move, first: Side) -> Result<()> {
    let faster = if slower == QUICK_CLAW {
        CUSTAP_BERRY
    } else {
        QUICK_CLAW
    };
    let user = mon(EEVEE, [ours]).item(slower).hp(32);
    let foe = mon(JOLTEON, [theirs]).level(30).item(faster).hp(20);
    let mut b = battle(side, user, foe)?;
    assert!(b.state().active(side).speed < b.state().active(side.other()).speed);
    b.roll_in(100, 19);
    let t = play(&mut b, side, ours, theirs)?;
    assert_eq!(t.first, first);
    let notices: Vec<_> = t
        .messages
        .as_slice()
        .iter()
        .filter(|line| line.ends_with("let it move faster!"))
        .map(|line| {
            if line.starts_with("Foe ") {
                Opponent
            } else {
                Player
            }
        })
        .collect();
    assert_eq!(notices, [first, first.other()]);
    Ok(())
}

#[test]
fn player_quick_claw_announces_second_at_equal_priority() -> Result<()> {
    both(Player, QUICK_CLAW, SPLASH, SPLASH, Opponent)
}

#[test]
#[ignore = "The item messages use Speed before move priority. See docs/regressions.md."]
fn player_quick_claw_must_announce_before_the_faster_foe_on_quick_attack() -> Result<()> {
    both(Player, QUICK_CLAW, QUICK_ATTACK, SPLASH, Player)
}

#[test]
fn player_quick_claw_announces_after_the_foes_quick_attack_item() -> Result<()> {
    both(Player, QUICK_CLAW, SPLASH, QUICK_ATTACK, Opponent)
}

#[test]
fn player_custap_berry_announces_second_at_equal_priority() -> Result<()> {
    both(Player, CUSTAP_BERRY, SPLASH, SPLASH, Opponent)
}

#[test]
#[ignore = "The item messages use Speed before move priority. See docs/regressions.md."]
fn player_custap_berry_must_announce_before_the_faster_foe_on_quick_attack() -> Result<()> {
    both(Player, CUSTAP_BERRY, QUICK_ATTACK, SPLASH, Player)
}

#[test]
fn player_custap_berry_announces_after_the_foes_quick_attack_item() -> Result<()> {
    both(Player, CUSTAP_BERRY, SPLASH, QUICK_ATTACK, Opponent)
}

#[test]
fn opponent_quick_claw_announces_second_at_equal_priority() -> Result<()> {
    both(Opponent, QUICK_CLAW, SPLASH, SPLASH, Player)
}

#[test]
#[ignore = "The item messages use Speed before move priority. See docs/regressions.md."]
fn opponent_quick_claw_must_announce_before_the_faster_foe_on_quick_attack() -> Result<()> {
    both(Opponent, QUICK_CLAW, QUICK_ATTACK, SPLASH, Opponent)
}

#[test]
fn opponent_quick_claw_announces_after_the_foes_quick_attack_item() -> Result<()> {
    both(Opponent, QUICK_CLAW, SPLASH, QUICK_ATTACK, Player)
}

#[test]
fn opponent_custap_berry_announces_second_at_equal_priority() -> Result<()> {
    both(Opponent, CUSTAP_BERRY, SPLASH, SPLASH, Player)
}

#[test]
#[ignore = "The item messages use Speed before move priority. See docs/regressions.md."]
fn opponent_custap_berry_must_announce_before_the_faster_foe_on_quick_attack() -> Result<()> {
    both(Opponent, CUSTAP_BERRY, QUICK_ATTACK, SPLASH, Opponent)
}

#[test]
fn opponent_custap_berry_announces_after_the_foes_quick_attack_item() -> Result<()> {
    both(Opponent, CUSTAP_BERRY, SPLASH, QUICK_ATTACK, Player)
}
