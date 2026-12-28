use super::*;

fn change(stat: Stat, movement: Move, ability: Ability, initial: i8, expected: i8) -> Result<()> {
    let mut b = Battle::builder(mon(SHUCKLE, [movement]).ability(ability), foe())
        .stage(Player, stat, initial)
        .start()?;
    b.turn(movement, SPLASH)?;
    assert_eq!(b.player().stage(stat), expected);
    Ok(())
}

fn haze(stat: Stat, action: Move, expected: i8) -> Result<()> {
    let mut b = Battle::builder(user(), mon(SNORLAX, [HAZE, SPLASH]))
        .stage(Player, stat, -3)
        .start()?;
    b.turn(SPLASH, action)?;
    assert_eq!(b.player().stage(stat), expected);
    Ok(())
}

fn pass(stat: Stat, action: Action, expected: i8) -> Result<()> {
    let mut b = Battle::builder([mon(MEW, [BATON_PASS]), mon(EEVEE, [SPLASH])], foe())
        .stage(Player, stat, 3)
        .start()?;
    b.turn(action, SPLASH)?;
    assert_eq!(b.player().slot, 2);
    assert_eq!(b.player().stage(stat), expected);
    Ok(())
}

macro_rules! stat_checks {
    ($name:ident,$stat:ident,$movement:ident,$amount:expr) => {
        mod $name {
            use super::*;
            #[test]
            fn a_boost_from_plus_five_stops_at_plus_six() -> Result<()> {
                change($stat, $movement, ability::GLUTTONY, 5, 6)
            }

            #[test]
            fn contrary_reverses_the_same_boost_at_plus_five() -> Result<()> {
                change($stat, $movement, ability::CONTRARY, 5, 5 - $amount)
            }

            #[test]
            fn contrary_stops_the_drop_at_minus_six() -> Result<()> {
                change($stat, $movement, ability::CONTRARY, -5, -6)
            }

            #[test]
            fn an_ordinary_boost_raises_the_stat_at_minus_five() -> Result<()> {
                change($stat, $movement, ability::GLUTTONY, -5, -5 + $amount)
            }

            #[test]
            fn haze_removes_the_drop() -> Result<()> {
                haze($stat, HAZE, 0)
            }

            #[test]
            fn the_drop_stays_without_haze() -> Result<()> {
                haze($stat, SPLASH, -3)
            }

            #[test]
            fn baton_pass_keeps_the_boost() -> Result<()> {
                pass($stat, BATON_PASS.into(), 3)
            }

            #[test]
            fn an_ordinary_switch_removes_the_boost() -> Result<()> {
                pass($stat, switch(2), 0)
            }
        }
    };
}

stat_checks!(attack, Attack, SWORDS_DANCE, 2);
stat_checks!(defense, Defense, BARRIER, 2);
stat_checks!(speed, Speed, AGILITY, 2);
stat_checks!(special_attack, SpAttack, NASTY_PLOT, 2);
stat_checks!(special_defense, SpDefense, AMNESIA, 2);
stat_checks!(accuracy, Accuracy, HONE_CLAWS, 1);
stat_checks!(evasion, Evasion, DOUBLE_TEAM, 1);
