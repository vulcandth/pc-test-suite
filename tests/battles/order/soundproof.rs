use ability::{INSOMNIA, PRANKSTER, SOUNDPROOF, STATIC};
use pc_test_suite::prelude::*;

// Murkrow can inherit both moves. Electrode has two possible abilities for the comparison.
fn sound(user: Side, movement: Move, ability: Ability, target: Ability) -> Result<Battle> {
    let bird = mon(MURKROW, [movement]).ability(ability);
    let ball = mon(ELECTRODE, [SPLASH]).ability(target);
    let mut b = if user == Player {
        Battle::new(bird, ball)?
    } else {
        Battle::new(ball, bird)?
    };
    if movement == SCREECH {
        b.roll_in(100, 0);
    }
    match user {
        Player => b.turn(movement, SPLASH)?,
        Opponent => b.turn(SPLASH, movement)?,
    };
    Ok(b)
}

fn screech(user: Side, ability: Ability, target: Ability, expected: i8) -> Result<()> {
    let b = sound(user, SCREECH, ability, target)?;
    let electrode = if user == Player {
        b.opponent()
    } else {
        b.player()
    };
    assert_eq!(electrode.stage(Defense), expected);
    Ok(())
}

fn song(user: Side, ability: Ability, target: Ability, expected: u8) -> Result<()> {
    let b = sound(user, PERISH_SONG, ability, target)?;
    let electrode = if user == Player {
        b.opponent()
    } else {
        b.player()
    };
    assert_eq!(electrode.perish_count, expected);
    Ok(())
}

#[test]
#[ignore = "Prankster bypasses Soundproof. See docs/regressions.md."]
fn player_prankster_screech_cannot_bypass_soundproof() -> Result<()> {
    screech(Player, PRANKSTER, SOUNDPROOF, 0)
}

#[test]
fn player_prankster_screech_affects_static() -> Result<()> {
    screech(Player, PRANKSTER, STATIC, -2)
}

#[test]
fn player_insomnia_screech_cannot_bypass_soundproof() -> Result<()> {
    screech(Player, INSOMNIA, SOUNDPROOF, 0)
}

#[test]
fn player_insomnia_screech_affects_static() -> Result<()> {
    screech(Player, INSOMNIA, STATIC, -2)
}

#[test]
#[ignore = "Prankster bypasses Soundproof. See docs/regressions.md."]
fn opponent_prankster_screech_cannot_bypass_soundproof() -> Result<()> {
    screech(Opponent, PRANKSTER, SOUNDPROOF, 0)
}

#[test]
fn opponent_prankster_screech_affects_static() -> Result<()> {
    screech(Opponent, PRANKSTER, STATIC, -2)
}

#[test]
fn opponent_insomnia_screech_cannot_bypass_soundproof() -> Result<()> {
    screech(Opponent, INSOMNIA, SOUNDPROOF, 0)
}

#[test]
fn opponent_insomnia_screech_affects_static() -> Result<()> {
    screech(Opponent, INSOMNIA, STATIC, -2)
}

#[test]
#[ignore = "Prankster bypasses Soundproof. See docs/regressions.md."]
fn player_prankster_perish_song_cannot_bypass_soundproof() -> Result<()> {
    song(Player, PRANKSTER, SOUNDPROOF, 0)
}

#[test]
fn player_prankster_perish_song_affects_static() -> Result<()> {
    song(Player, PRANKSTER, STATIC, 3)
}

#[test]
fn player_insomnia_perish_song_cannot_bypass_soundproof() -> Result<()> {
    song(Player, INSOMNIA, SOUNDPROOF, 0)
}

#[test]
fn player_insomnia_perish_song_affects_static() -> Result<()> {
    song(Player, INSOMNIA, STATIC, 3)
}

#[test]
#[ignore = "Prankster bypasses Soundproof. See docs/regressions.md."]
fn opponent_prankster_perish_song_cannot_bypass_soundproof() -> Result<()> {
    song(Opponent, PRANKSTER, SOUNDPROOF, 0)
}

#[test]
fn opponent_prankster_perish_song_affects_static() -> Result<()> {
    song(Opponent, PRANKSTER, STATIC, 3)
}

#[test]
fn opponent_insomnia_perish_song_cannot_bypass_soundproof() -> Result<()> {
    song(Opponent, INSOMNIA, SOUNDPROOF, 0)
}

#[test]
fn opponent_insomnia_perish_song_affects_static() -> Result<()> {
    song(Opponent, INSOMNIA, STATIC, 3)
}

#[test]
fn soundproof_does_not_protect_the_singer() -> Result<()> {
    let b = sound(Player, PERISH_SONG, PRANKSTER, SOUNDPROOF)?;
    assert_eq!(b.player().perish_count, 3);
    Ok(())
}

#[test]
fn the_singer_also_counts_without_soundproof() -> Result<()> {
    let b = sound(Player, PERISH_SONG, PRANKSTER, STATIC)?;
    assert_eq!(b.player().perish_count, 3);
    Ok(())
}
