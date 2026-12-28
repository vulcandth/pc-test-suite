use super::*;

fn direct(action: Move, movement: Move, hit: bool, applied: fn(&Turn) -> bool) -> Result<()> {
    let mut b = Battle::new(
        mon(MEW, [action]).item(item::LEFTOVERS),
        mon(EEVEE, [movement]),
    )?;
    if hit {
        b.accuracy_roll(Opponent, 0);
    }
    let t = b.turn(action, movement)?;
    assert_eq!(t.first, Player);
    assert_eq!(applied(&t), hit);
    assert_eq!(
        t.before.opponent.pp(movement) - t.after.opponent.pp(movement),
        1
    );
    Ok(())
}

macro_rules! attack {
    ($name:ident,$movement:expr,$check:expr) => {
        mod $name {
            use super::*;
            #[test]
            fn protect_stops_the_effect() -> Result<()> {
                direct(PROTECT, $movement, false, $check)
            }
            #[test]
            fn endure_permits_the_effect() -> Result<()> {
                direct(ENDURE, $movement, true, $check)
            }
        }
    };
}

attack!(dragon_rage, DRAGON_RAGE, |t| t.before.player.hp
    - t.before_residual.player.hp
    == 40);
attack!(hyper_voice, HYPER_VOICE, |t| t.before_residual.player.hp
    < t.before.player.hp);
attack!(double_kick, DOUBLE_KICK, |t| t.before_residual.player.hp
    < t.before.player.hp);
attack!(thunder_wave, THUNDER_WAVE, |t| t.after.player.status
    == Status::Paralysis);
attack!(will_o_wisp, WILL_O_WISP, |t| t.after.player.status
    == Status::Burn);
attack!(sing, SING, |t| matches!(
    t.after.player.status,
    Status::Sleep(_)
));
attack!(leech_seed, LEECH_SEED, |t| t.after.player.seeded());
attack!(wrap, WRAP, |t| t.after.player.wrap_turns > 0);
attack!(growl, GROWL, |t| t.after.player.stage(Attack) == -1);
attack!(confuse_ray, CONFUSE_RAY, |t| t.after.player.confused());
attack!(screech, SCREECH, |t| t.after.player.stage(Defense) == -2);
attack!(swagger, SWAGGER, |t| t.after.player.stage(Attack) == 2);
attack!(thief, THIEF, |t| t.after.opponent.item == item::LEFTOVERS);

attack!(knock_off, KNOCK_OFF, |t| t.after.player.item
    == item::NO_ITEM);
attack!(trick, TRICK, |t| t.after.opponent.item == item::LEFTOVERS);
attack!(disable, DISABLE, |t| t.after.player.disable_turns == 4);
attack!(encore, ENCORE, |t| t.after.player.encore_turns == 3);

attack!(toxic, TOXIC, |t| t.after.player.status == Status::Toxic);
