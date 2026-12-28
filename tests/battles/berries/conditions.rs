use super::*;
use Status::{Burn, Freeze, Healthy, Paralysis, Poison, Sleep, Toxic};
use ability::{ADAPTABILITY, ROCK_HEAD, UNNERVE};
use item::{
    ASPEAR_BERRY, CHERI_BERRY, CHESTO_BERRY, LUM_BERRY, PECHA_BERRY, PERSIM_BERRY, RAWST_BERRY,
};

// The faster attacker gives the status before the holder can act.
fn cure(
    side: Side,
    movement: Move,
    berry: Item,
    ability: Ability,
    expected: Status,
    eaten: bool,
) -> Result<()> {
    let user = mon(EEVEE, [SPLASH])
        .level(55)
        .item(berry)
        .ability(ADAPTABILITY);
    let other = mon(AERODACTYL, [movement]).level(40).ability(ability);
    let mut b = battle(side, user, other)?;
    b.accuracy_roll(side.other(), 0);
    if matches!(movement, ICE_BEAM | POISON_STING) {
        b.roll_in(24, 23).roll_in(100, 0);
    }
    if movement == SING {
        b.roll_in(3, 0);
    }
    if movement == ICE_BEAM {
        b.optional_roll_in(5, 1);
    }
    if movement == CONFUSE_RAY {
        b.optional_roll_in(3, 1);
    }
    let t = play(&mut b, side, SPLASH, movement)?;
    assert_eq!(t.first, side.other());
    let user = t.after_first.active(side);
    assert_eq!(user.status, expected);
    assert_eq!(user.confused(), movement == CONFUSE_RAY && !eaten);
    let kept = if eaten { NO_ITEM } else { berry };
    assert_eq!(user.item, kept);
    if expected == Healthy && !user.confused() {
        t.messages.assert_contains("used Splash!");
    }
    held(&b, side, kept)
}

macro_rules! status_cure {
    ($name:ident, $attack:ident, $status:expr, $item:ident, $other:ident) => {
        mod $name {
            use super::*;
            both_sides!(
                the_correct_berry_cures_before_the_action,
                cure($attack, $item, ROCK_HEAD, Healthy, true)
            );
            both_sides!(
                a_different_berry_stays_held,
                cure($attack, $other, ROCK_HEAD, $status, false)
            );
            both_sides!(
                lum_cures_before_the_action,
                cure($attack, LUM_BERRY, ROCK_HEAD, Healthy, true)
            );
            both_sides!(
                unnerve_blocks_the_correct_berry,
                cure($attack, $item, UNNERVE, $status, false)
            );
            both_sides!(
                unnerve_blocks_lum,
                cure($attack, LUM_BERRY, UNNERVE, $status, false)
            );
        }
    };
}

status_cure!(sleep, SING, Sleep(2), CHESTO_BERRY, PERSIM_BERRY);
status_cure!(freeze, ICE_BEAM, Freeze, ASPEAR_BERRY, RAWST_BERRY);
status_cure!(burn, WILL_O_WISP, Burn, RAWST_BERRY, ASPEAR_BERRY);
status_cure!(
    paralysis,
    THUNDER_WAVE,
    Paralysis,
    CHERI_BERRY,
    CHESTO_BERRY
);
status_cure!(poison, POISON_STING, Poison, PECHA_BERRY, CHERI_BERRY);
status_cure!(bad_poison, TOXIC, Toxic, PECHA_BERRY, RAWST_BERRY);
status_cure!(confusion, CONFUSE_RAY, Healthy, PERSIM_BERRY, PECHA_BERRY);
