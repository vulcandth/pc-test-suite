use super::*;

fn initial(side: Side, values: [u8; 10]) -> Result<()> {
    let b = teams().random(values).start()?;
    assert_eq!(b.random(side)?, LinkRandom { values, index: 0 });
    Ok(())
}

both_sides!(the_first_value_can_be_zero, initial(STREAM));
both_sides!(
    the_last_allowed_value_can_start_the_sequence,
    initial([252, 0, 2, 3, 4, 5, 6, 7, 8, 9])
);

fn invalid(value: u8) -> Result<()> {
    let result = teams().random([value; 10]).start();
    let error = result.err().expect("reserved link byte was accepted");
    assert!(error.to_string().contains("0..=252"));
    Ok(())
}

#[test]
fn fd_is_a_preamble_byte() -> Result<()> {
    invalid(0xfd)
}

#[test]
fn fe_is_the_no_data_byte() -> Result<()> {
    invalid(0xfe)
}

#[test]
fn ff_ends_a_patch_list() -> Result<()> {
    invalid(0xff)
}

#[test]
fn both_consoles_use_the_clock_sources_generated_sequence() -> Result<()> {
    let b = LinkBattle::new(mon(SQUIRTLE, MOVES), mon(BULBASAUR, MOVES))?;
    let initial = b.random(Player)?;
    assert!(initial.values.iter().all(|&value| value < 0xfd));
    assert_ne!(initial.values, [0; 10]);
    assert_eq!(b.random(Opponent)?, initial);
    Ok(())
}

fn draws(side: Side, choice: Move, used: &[u8]) -> Result<()> {
    let mut b = ready()?;
    let t = play(&mut b, side, choice, SPLASH)?;
    for console in [Player, Opponent] {
        let view = t.view(console);
        assert_eq!(view.rolls, used);
        assert_eq!(usize::from(view.random.index), used.len());
    }
    Ok(())
}

both_sides!(
    tackle_uses_accuracy_critical_and_damage_bytes,
    draws(TACKLE, &[0, 8, 15])
);
both_sides!(splash_uses_no_random_bytes, draws(SPLASH, &[]));

fn block(side: Side, turns: u8, expected: LinkRandom, rolls: &[u8]) -> Result<()> {
    let mut b = start(side, mon(RAICHU, [TACKLE, QUICK_ATTACK]), wall())?;
    for _ in 1..turns {
        play(&mut b, side, TACKLE, SPLASH)?;
    }
    let t = play(&mut b, side, TACKLE, SPLASH)?;
    for c in [Player, Opponent] {
        let view = t.view(c);
        assert_eq!(view.rolls, rolls);
        assert_eq!(view.random, expected);
    }
    Ok(())
}

// The ninth value triggers the update. The tenth value is not an input to a roll.
const NEXT: [u8; 10] = [1, 41, 76, 70, 116, 0, 240, 46, 228, 237];
both_sides!(
    the_sixth_byte_keeps_the_original_block,
    block(
        2,
        LinkRandom {
            values: STREAM,
            index: 6
        },
        &[65, 23, 51]
    )
);
both_sides!(
    the_ninth_byte_updates_all_ten_seeds,
    block(
        3,
        LinkRandom {
            values: NEXT,
            index: 0
        },
        &[99, 9, 199]
    )
);
both_sides!(
    the_next_turn_starts_at_the_first_new_seed,
    block(
        4,
        LinkRandom {
            values: NEXT,
            index: 3
        },
        &[1, 41, 76]
    )
);

#[test]
fn replaying_a_team_pair_starts_at_turn_one() -> Result<()> {
    let mut first = ready()?;
    first.turn(TACKLE, SPLASH)?;
    let fresh = ready()?;
    for console in [Player, Opponent] {
        assert_eq!(
            fresh.random(console)?,
            LinkRandom {
                values: STREAM,
                index: 0
            }
        );
        assert_eq!(fresh.state(console).turns, 0);
        assert_eq!(first.random(console)?.index, 3);
    }
    Ok(())
}
