use super::*;

#[derive(Clone, Copy)]
enum ResultOfMove {
    Return,
    Blocked,
    WrongCategory,
}
use ResultOfMove::*;

// The type of the member that enters determines immunity to the reply.
fn pivot(
    side: Side,
    reply: Move,
    attack: Move,
    outgoing: Species,
    incoming: Species,
    result: ResultOfMove,
) -> Result<()> {
    let target = mon(MEW, [reply]);
    let other = [mon(outgoing, [attack]).level(30), mon(incoming, [SPLASH])];
    let mut b = battle(side, target, other)?;
    b.roll_in(24, 23).roll_in(16, 15);
    let t = play(&mut b, side, reply, attack)?;
    let loss = one_hit(&t, side);
    assert!(loss > 0);
    let current = t.after.active(side.other());
    assert_eq!(current.slot, 2);
    assert_eq!(current.species, incoming);
    assert_eq!(
        b.party(side.other(), 1)?.hp,
        t.before.active(side.other()).hp
    );
    let returned = current.max_hp - current.hp;
    match result {
        Return => assert_eq!(returned, 2 * loss),
        Blocked => {
            assert_eq!(returned, 0);
            t.messages.assert_contains("It doesn't affect");
        }
        WrongCategory => {
            assert_eq!(returned, 0);
            t.messages.assert_has("But it failed!");
        }
    }
    Ok(())
}

// A manual switch has no hit. A pivot with no reserve still deals damage.
fn switch_only(side: Side, reply: Move) -> Result<()> {
    let mut b = battle(
        side,
        mon(MEW, [reply]),
        [mon(EEVEE, [SPLASH]), mon(SNORLAX, [SPLASH])],
    )?;
    let t = play(&mut b, side, reply, switch(2))?;
    let other = t.after.active(side.other());
    assert_eq!(other.slot, 2);
    assert_eq!(other.hp, other.max_hp);
    t.messages.assert_has("But it failed!");
    Ok(())
}

fn alone(side: Side, reply: Move, attack: Move) -> Result<()> {
    let mut b = battle(side, mon(MEW, [reply]), mon(MEW, [attack]).level(30))?;
    b.roll_in(24, 23).roll_in(16, 15);
    let t = play(&mut b, side, reply, attack)?;
    let loss = one_hit(&t, side);
    assert!(loss > 0);
    answer(&t, side, loss * 2);
    Ok(())
}

both_sides!(
    counter_hits_the_replacement_after_u_turn,
    pivot(COUNTER, U_TURN, MEW, SNORLAX, Return)
);
both_sides!(
    counter_respects_the_replacements_immunity,
    pivot(COUNTER, U_TURN, MEW, GASTLY, Blocked)
);
both_sides!(
    counter_ignores_the_departing_members_immunity,
    pivot(COUNTER, U_TURN, GASTLY, SNORLAX, Return)
);
both_sides!(
    mirror_coat_cannot_return_u_turn,
    pivot(MIRROR_COAT, U_TURN, MEW, SNORLAX, WrongCategory)
);
both_sides!(counter_fails_after_a_manual_switch, switch_only(COUNTER));
both_sides!(counter_hits_the_last_user_of_u_turn, alone(COUNTER, U_TURN));
both_sides!(
    mirror_coat_hits_the_replacement_after_volt_switch,
    pivot(MIRROR_COAT, VOLT_SWITCH, MEW, SNORLAX, Return)
);
both_sides!(
    mirror_coat_respects_the_replacements_immunity,
    pivot(MIRROR_COAT, VOLT_SWITCH, MEW, UMBREON, Blocked)
);
both_sides!(
    mirror_coat_ignores_the_departing_members_immunity,
    pivot(MIRROR_COAT, VOLT_SWITCH, UMBREON, SNORLAX, Return)
);
both_sides!(
    counter_cannot_return_volt_switch,
    pivot(COUNTER, VOLT_SWITCH, MEW, SNORLAX, WrongCategory)
);
both_sides!(
    mirror_coat_fails_after_a_manual_switch,
    switch_only(MIRROR_COAT)
);
both_sides!(
    mirror_coat_hits_the_last_user_of_volt_switch,
    alone(MIRROR_COAT, VOLT_SWITCH)
);
