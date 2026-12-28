//! The columns use the test suite stat order. See docs/mechanics.md for the chart.
use pc_test_suite::prelude::*;

fn check(nature: pc_test_suite::Nature, enabled: bool, expected: [u16; 5]) -> Result<()> {
    let b = Battle::builder(mon(MEW, [SPLASH]).nature(nature), mon(EEVEE, [SPLASH]))
        .natures(enabled)
        .start()?;
    let p = b.player();
    assert_eq!(
        [p.attack, p.defense, p.speed, p.sp_attack, p.sp_defense],
        expected
    );
    assert_eq!(p.max_hp, 175);
    Ok(())
}

macro_rules! nature_case {
    ($name:ident, $nature:ident, $values:expr) => {
        mod $name {
            use super::*;

            #[test]
            fn uses_the_chart_values() -> Result<()> {
                check(nature::$nature, true, $values)
            }

            #[test]
            fn no_stat_change_with_natures_off() -> Result<()> {
                check(nature::$nature, false, [120; 5])
            }
        }
    };
}

// Attack, Defense, Speed, Special Attack, Special Defense.
nature_case!(hardy, HARDY, [120; 5]);
nature_case!(lonely, LONELY, [132, 108, 120, 120, 120]);
nature_case!(brave, BRAVE, [132, 120, 108, 120, 120]);
nature_case!(adamant, ADAMANT, [132, 120, 120, 108, 120]);
nature_case!(naughty, NAUGHTY, [132, 120, 120, 120, 108]);

nature_case!(bold, BOLD, [108, 132, 120, 120, 120]);
nature_case!(docile, DOCILE, [120; 5]);
nature_case!(relaxed, RELAXED, [120, 132, 108, 120, 120]);
nature_case!(impish, IMPISH, [120, 132, 120, 108, 120]);
nature_case!(lax, LAX, [120, 132, 120, 120, 108]);

nature_case!(timid, TIMID, [108, 120, 132, 120, 120]);
nature_case!(hasty, HASTY, [120, 108, 132, 120, 120]);
nature_case!(serious, SERIOUS, [120; 5]);
nature_case!(jolly, JOLLY, [120, 120, 132, 108, 120]);
nature_case!(naive, NAIVE, [120, 120, 132, 120, 108]);

nature_case!(modest, MODEST, [108, 120, 120, 132, 120]);
nature_case!(mild, MILD, [120, 108, 120, 132, 120]);
nature_case!(quiet, QUIET, [120, 120, 108, 132, 120]);
nature_case!(bashful, BASHFUL, [120; 5]);
nature_case!(rash, RASH, [120, 120, 120, 132, 108]);

nature_case!(calm, CALM, [108, 120, 120, 120, 132]);
nature_case!(gentle, GENTLE, [120, 108, 120, 120, 132]);
nature_case!(sassy, SASSY, [120, 120, 108, 120, 132]);
nature_case!(careful, CAREFUL, [120, 120, 120, 108, 132]);
nature_case!(quirky, QUIRKY, [120; 5]);
