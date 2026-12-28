use pc_test_suite::prelude::*;

fn trapped(held: pc_test_suite::Item) -> Result<Battle> {
    Battle::new(
        [
            mon(EEVEE, [SPLASH])
                .ability(ability::ADAPTABILITY)
                .item(held),
            mon(PIKACHU, [SPLASH]),
        ],
        mon(DIGLETT, [SPLASH]).ability(ability::ARENA_TRAP),
    )
}
#[test]
fn permits_a_switch_despite_arena_trap() -> Result<()> {
    let mut b = trapped(item::SHED_SHELL)?;
    b.turn(switch(2), SPLASH)?;
    assert_eq!(b.player().slot, 2);
    Ok(())
}

#[test]
fn arena_trap_blocks_a_switch_without_the_shell() -> Result<()> {
    let b = trapped(item::NO_ITEM)?;
    let e = b.check_action(Player, switch(2)).unwrap_err();
    assert!(e.to_string().contains("trapped"));
    Ok(())
}
