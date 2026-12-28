use super::*;

fn copy(side: Side, slot: u8, expected: Species) -> Result<()> {
    let b = ready()?;
    let local = b.party(side, Player, slot)?;
    let remote = b.party(side.other(), Opponent, slot)?;
    assert_eq!(local.species, expected);
    assert_eq!(remote, local);
    Ok(())
}

#[test]
fn player_slot_1_contains_squirtle() -> Result<()> {
    copy(Player, 1, SQUIRTLE)
}

#[test]
fn player_slot_2_contains_pikachu() -> Result<()> {
    copy(Player, 2, PIKACHU)
}

#[test]
fn player_slot_3_contains_sandshrew() -> Result<()> {
    copy(Player, 3, SANDSHREW)
}

#[test]
fn player_slot_4_contains_marill() -> Result<()> {
    copy(Player, 4, MARILL)
}

#[test]
fn player_slot_5_contains_sylveon() -> Result<()> {
    copy(Player, 5, SYLVEON)
}

#[test]
fn player_slot_6_contains_mew() -> Result<()> {
    copy(Player, 6, MEW)
}

#[test]
fn opponent_slot_1_contains_bulbasaur() -> Result<()> {
    copy(Opponent, 1, BULBASAUR)
}

#[test]
fn opponent_slot_2_contains_eevee() -> Result<()> {
    copy(Opponent, 2, EEVEE)
}

#[test]
fn opponent_slot_3_contains_sandshrew() -> Result<()> {
    copy(Opponent, 3, SANDSHREW)
}

#[test]
fn opponent_slot_4_contains_cubone() -> Result<()> {
    copy(Opponent, 4, CUBONE)
}

#[test]
fn opponent_slot_5_contains_flareon() -> Result<()> {
    copy(Opponent, 5, FLAREON)
}

#[test]
fn opponent_slot_6_contains_abra() -> Result<()> {
    copy(Opponent, 6, ABRA)
}

fn identity(side: Side, id: u16) -> Result<()> {
    let b = ready()?;
    assert_eq!(b.emulator(side).word("wPlayerID")?, id);
    assert_eq!(b.emulator(side.other()).word("wOTPlayerID")?, id);
    Ok(())
}

#[test]
fn one_reserved_byte_in_the_player_id_survives_the_transfer() -> Result<()> {
    identity(Player, 0xfe01)
}

#[test]
fn two_reserved_bytes_in_the_opponent_id_survive_the_transfer() -> Result<()> {
    identity(Opponent, 0xfefe)
}

fn reserved(side: Side, slot: u8) -> Result<()> {
    let b = ready()?;
    let outgoing = b.emulator(side).word(&format!("wPartyMon{slot}ID"))?;
    let incoming = b
        .emulator(side.other())
        .word(&format!("wOTPartyMon{slot}ID"))?;
    assert!(outgoing.to_be_bytes().contains(&0xfe));
    assert_eq!(incoming, outgoing);
    Ok(())
}

both_sides!(restores_reserved_bytes_in_the_first_members_id, reserved(1));
both_sides!(restores_reserved_bytes_in_the_sixth_members_id, reserved(6));

// The DVs of the last member are in the second patch list.
fn dvs(side: Side, values: [u8; 3]) -> Result<()> {
    let b = ready()?;
    assert_eq!(
        b.emulator(side.other()).read::<3>("wOTPartyMon6DVs")?,
        values
    );
    Ok(())
}

#[test]
fn the_last_player_member_keeps_fe_fd_and_ff_in_order() -> Result<()> {
    dvs(Player, [0xfe, 0xfd, 0xff])
}

#[test]
fn the_last_opponent_member_keeps_ff_fd_and_fe_in_order() -> Result<()> {
    dvs(Opponent, [0xff, 0xfd, 0xfe])
}

#[test]
fn an_id_without_reserved_bytes_stays_intact() -> Result<()> {
    let b = teams().trainer_ids(0x1234, 0x5678).start()?;
    assert_eq!(b.emulator(Player).word("wOTPlayerID")?, 0x5678);
    assert_eq!(b.emulator(Opponent).word("wOTPlayerID")?, 0x1234);
    Ok(())
}

#[test]
fn the_opening_has_a_two_way_packet_with_the_battle_header() -> Result<()> {
    let b = ready()?;
    assert!(
        b.opening_bytes()
            .iter()
            .any(|v| v.player == 0x85 && v.opponent == Some(0x85))
    );
    Ok(())
}

#[test]
fn each_console_sees_the_other_trainers_name() -> Result<()> {
    let b = ready()?;
    b.messages(Player).assert_has("PB wants to battle!");
    b.messages(Opponent).assert_has("PA wants to battle!");
    Ok(())
}

fn held_item(side: Side, item: Item) -> Result<()> {
    let b = start(side, wall().item(item), mon(RAICHU, [SPLASH]))?;
    assert_eq!(b.state(side.other()).opponent.item, item);
    Ok(())
}

both_sides!(
    a_held_berry_reaches_the_remote_team,
    held_item(item::ORAN_BERRY)
);
both_sides!(an_empty_item_slot_stays_empty, held_item(item::NO_ITEM));

fn remaining(side: Side, amount: u8) -> Result<()> {
    let b = start(side, wall().pp(TACKLE, amount), mon(RAICHU, [SPLASH]))?;
    assert_eq!(b.state(side.other()).opponent.pp(TACKLE), amount);
    Ok(())
}

both_sides!(a_spent_move_has_no_pp, remaining(0));
both_sides!(the_last_pp_crosses_the_cable, remaining(1));
