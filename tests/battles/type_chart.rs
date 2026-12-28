//! The Generation VI chart is specified in FEATURES.md. Expectations are
//! independent of the ROM, checked against https://pokemondb.net/type.
//! Each attack/defense pair is an independently runnable Rust test.
use pc_test_suite::{Emulator, Result, Rom, Type, moves, types};

// The game stores a multiplier with four fractional bits.
const NORMAL_HIT: u8 = 16;

fn matchup(attack: Type, primary: Type, secondary: Type) -> Result<u8> {
    chart(attack, primary, secondary, false)
}

fn chart(attack: Type, primary: Type, secondary: Type, inverse: bool) -> Result<u8> {
    // Exercise the CPU routine directly. This also lets us test types that
    // have no single-type species without a special party or a second attack.
    let mut emu = Emulator::new(Rom::configured()?)?;
    emu.run_to("CrystalIntroSequence", 600)?;
    emu.call("ClearBattleRAM")?;
    emu.set("hBattleTurn", 0)?;
    emu.set("wBattleType", if inverse { 10 } else { 0 })?;
    emu.set("wPlayerMoveStructAnimation", moves::TACKLE.id())?; // no powder effects
    emu.set("wPlayerMoveStructType", attack.id())?;
    emu.write("wEnemyMonType1", &[primary.id(), secondary.id()])?;
    emu.call("BattleCheckTypeMatchup")?;
    emu.byte("wTypeMatchup")
}

macro_rules! defenders {
    ($($case:ident $target:ident,)+) => {
        $(
            #[test]
            fn $case() -> Result<()> {
                check(types::$target, false)
            }
        )+
        mod inverse {
            use super::*;

            $(
                #[test]
                fn $case() -> Result<()> {
                    check(types::$target, true)
                }
            )+
        }
    };
}

macro_rules! attack {
    ($module:ident, $attacker:ident,
     double [$($weak:ident),*], half [$($resists:ident),*], zero [$($immune:ident),*]) => {
        mod $module {
            use super::*;

            fn check(defender: Type, inverse: bool) -> Result<()> {
                let normal = match defender {
                    $(types::$weak => NORMAL_HIT * 2,)*
                    $(types::$resists => NORMAL_HIT / 2,)*
                    $(types::$immune => 0,)*
                    _ => NORMAL_HIT,
                };
                let attacker = types::$attacker;
                let expected = if !inverse || normal == NORMAL_HIT {
                    normal
                } else if normal > NORMAL_HIT {
                    NORMAL_HIT / 2
                } else {
                    NORMAL_HIT * 2
                };
                let actual = chart(attacker, defender, defender, inverse)?;
                assert_eq!(actual, expected, "{attacker:?} against {defender:?} (units of 1/16)");
                Ok(())
            }

            defenders! {
                against_normal NORMAL,
                against_fire FIRE,
                against_water WATER,
                against_electric ELECTRIC,
                against_grass GRASS,
                against_ice ICE,
                against_fighting FIGHTING,
                against_poison POISON,
                against_ground GROUND,
                against_flying FLYING,
                against_psychic PSYCHIC,
                against_bug BUG,
                against_rock ROCK,
                against_ghost GHOST,
                against_dragon DRAGON,
                against_dark DARK,
                against_steel STEEL,
                against_fairy FAIRY,
            }
        }
    };
}

attack!(normal, NORMAL,
    double [],
    half [ROCK, STEEL],
    zero [GHOST]);
attack!(fire, FIRE,
    double [GRASS, ICE, BUG, STEEL],
    half [FIRE, WATER, ROCK, DRAGON],
    zero []);
attack!(water, WATER,
    double [FIRE, GROUND, ROCK],
    half [WATER, GRASS, DRAGON],
    zero []);
attack!(electric, ELECTRIC,
    double [WATER, FLYING],
    half [ELECTRIC, GRASS, DRAGON],
    zero [GROUND]);
attack!(grass, GRASS,
    double [WATER, GROUND, ROCK],
    half [FIRE, GRASS, POISON, FLYING, BUG, DRAGON, STEEL],
    zero []);
attack!(ice, ICE,
    double [GRASS, GROUND, FLYING, DRAGON],
    half [FIRE, WATER, ICE, STEEL],
    zero []);
attack!(fighting, FIGHTING,
    double [NORMAL, ICE, ROCK, DARK, STEEL],
    half [POISON, FLYING, PSYCHIC, BUG, FAIRY],
    zero [GHOST]);
attack!(poison, POISON,
    double [GRASS, FAIRY],
    half [POISON, GROUND, ROCK, GHOST],
    zero [STEEL]);
attack!(ground, GROUND,
    double [FIRE, ELECTRIC, POISON, ROCK, STEEL],
    half [GRASS, BUG],
    zero [FLYING]);
attack!(flying, FLYING,
    double [GRASS, FIGHTING, BUG],
    half [ELECTRIC, ROCK, STEEL],
    zero []);
attack!(psychic, PSYCHIC,
    double [FIGHTING, POISON],
    half [PSYCHIC, STEEL],
    zero [DARK]);
attack!(bug, BUG,
    double [GRASS, PSYCHIC, DARK],
    half [FIRE, FIGHTING, POISON, FLYING, GHOST, STEEL, FAIRY],
    zero []);
attack!(rock, ROCK,
    double [FIRE, ICE, FLYING, BUG],
    half [FIGHTING, GROUND, STEEL],
    zero []);
attack!(ghost, GHOST,
    double [PSYCHIC, GHOST],
    half [DARK],
    zero [NORMAL]);
attack!(dragon, DRAGON, double[DRAGON], half[STEEL], zero[FAIRY]);
attack!(dark, DARK,
    double [PSYCHIC, GHOST],
    half [FIGHTING, DARK, FAIRY],
    zero []);
attack!(steel, STEEL,
    double [ICE, ROCK, FAIRY],
    half [FIRE, WATER, ELECTRIC, STEEL],
    zero []);
attack!(fairy, FAIRY,
    double [FIGHTING, DRAGON, DARK],
    half [FIRE, POISON, STEEL],
    zero []);

#[test]
fn stacked_weaknesses_quadruple_damage() -> Result<()> {
    assert_eq!(
        matchup(types::WATER, types::ROCK, types::GROUND)?,
        4 * NORMAL_HIT
    );
    Ok(())
}

#[test]
fn stacked_resistances_quarter_damage() -> Result<()> {
    assert_eq!(
        matchup(types::GRASS, types::BUG, types::FLYING)?,
        NORMAL_HIT / 4
    );
    Ok(())
}

#[test]
fn weakness_cancels_resistance() -> Result<()> {
    assert_eq!(matchup(types::FIRE, types::WATER, types::ICE)?, NORMAL_HIT);
    Ok(())
}

#[test]
fn immunity_overrides_weakness() -> Result<()> {
    assert_eq!(matchup(types::ELECTRIC, types::WATER, types::GROUND)?, 0);
    Ok(())
}

mod inverse {
    use super::*;

    #[test]
    fn stacked_weaknesses_quarter_damage() -> Result<()> {
        assert_eq!(
            chart(types::WATER, types::ROCK, types::GROUND, true)?,
            NORMAL_HIT / 4
        );
        Ok(())
    }

    #[test]
    fn stacked_resistances_quadruple_damage() -> Result<()> {
        assert_eq!(
            chart(types::GRASS, types::BUG, types::FLYING, true)?,
            NORMAL_HIT * 4
        );
        Ok(())
    }

    #[test]
    fn weakness_still_cancels_resistance() -> Result<()> {
        assert_eq!(
            chart(types::FIRE, types::WATER, types::ICE, true)?,
            NORMAL_HIT
        );
        Ok(())
    }

    #[test]
    fn immunity_cancels_a_weakness() -> Result<()> {
        assert_eq!(
            chart(types::ELECTRIC, types::WATER, types::GROUND, true)?,
            NORMAL_HIT
        );
        Ok(())
    }
}
