//! The receptionists use a different option check for each room.
use super::*;
use LinkRoom::*;
use LinkStatus::*;

fn both(a: impl Into<LinkRequest>, b: impl Into<LinkRequest>, expected: LinkStatus) -> Result<()> {
    let club = CableClub::check(a, b)?;
    assert!(!club.bytes.is_empty());
    assert_eq!(club.status(Player), expected);
    assert_eq!(club.status(Opponent), expected);
    Ok(())
}

#[test]
fn matching_trade_requests_can_enter() -> Result<()> {
    both(TradeCenter, TradeCenter, Ready)
}

#[test]
fn matching_battle_requests_can_enter() -> Result<()> {
    both(Colosseum, Colosseum, Ready)
}

#[test]
fn a_battle_request_cannot_join_a_trade() -> Result<()> {
    both(TradeCenter, Colosseum, WrongRoom)
}

#[test]
fn a_trade_request_cannot_join_a_battle() -> Result<()> {
    both(Colosseum, TradeCenter, WrongRoom)
}

#[test]
fn both_games_receive_the_partner_protocol() -> Result<()> {
    let club = CableClub::check(TradeCenter, TradeCenter)?;
    for side in [Player, Opponent] {
        assert_eq!(club.status(side), Ready);
        let game = club.emulator(side);
        assert_eq!(game.word("wLinkOtherPlayerVersion")?, 5);
        assert_eq!(game.word("wLinkOtherPlayerMinTradeVersion")?, 5);
    }
    Ok(())
}

#[test]
fn the_trade_center_accepts_a_newer_partner_that_supports_protocol_five() -> Result<()> {
    let club = CableClub::check(TradeCenter, TradeCenter)?;
    assert!(club.accepts_protocol(Player, 6, 5)?);
    Ok(())
}

#[test]
fn the_trade_center_rejects_a_partner_that_requires_protocol_six() -> Result<()> {
    let club = CableClub::check(TradeCenter, TradeCenter)?;
    assert!(!club.accepts_protocol(Player, 6, 6)?);
    Ok(())
}

#[test]
fn the_trade_center_rejects_the_old_party_format() -> Result<()> {
    let club = CableClub::check(TradeCenter, TradeCenter)?;
    assert!(!club.accepts_protocol(Player, 4, 4)?);
    Ok(())
}

#[test]
fn the_colosseum_requires_the_same_protocol() -> Result<()> {
    let club = CableClub::check(Colosseum, Colosseum)?;
    assert!(!club.accepts_protocol(Player, 6, 5)?);
    Ok(())
}

#[test]
fn the_colosseum_accepts_the_same_protocol() -> Result<()> {
    let club = CableClub::check(Colosseum, Colosseum)?;
    assert!(club.accepts_protocol(Player, 5, 5)?);
    Ok(())
}

macro_rules! option {
    ($module:ident, $name:ident, $value:expr) => {
        mod $module {
            use super::*;

            #[test]
            fn a_difference_permits_a_trade() -> Result<()> {
                both(
                    TradeCenter,
                    LinkRequest::new(TradeCenter).$name($value),
                    Ready,
                )
            }

            #[test]
            fn a_difference_prevents_a_battle() -> Result<()> {
                both(
                    Colosseum,
                    LinkRequest::new(Colosseum).$name($value),
                    WrongOptions,
                )
            }
        }
    };
}

option!(ability_setting, abilities, false);
option!(nature_setting, natures, false);
option!(perfect_dvs, perfect_dvs, true);
option!(move_split, move_split, false);
option!(effort, effort, Effort::Off);

#[test]
fn different_evolution_timing_permits_a_battle() -> Result<()> {
    both(
        Colosseum,
        LinkRequest::new(Colosseum).evolution(Evolution::DuringBattle),
        Ready,
    )
}

fn check_item(slot: usize, item: Item, expected: LinkStatus) -> Result<()> {
    let mut team = vec![mon(EEVEE, [SPLASH]); 6];
    team[slot - 1] = mon(PIKACHU, [SPLASH]).item(item);
    let club = CableClub::check(LinkRequest::new(TradeCenter).party(team), TradeCenter)?;
    assert_eq!(club.status(Player), expected);
    if expected == Mail {
        assert_eq!(club.status(Opponent), Waiting);
        assert!(club.bytes.is_empty());
    } else {
        assert_eq!(club.status(Opponent), Ready);
        assert!(!club.bytes.is_empty());
    }
    Ok(())
}

#[test]
fn mail_on_the_first_member_prevents_trade_entry() -> Result<()> {
    check_item(1, item::FLOWER_MAIL, Mail)
}

#[test]
fn mail_on_a_reserve_prevents_trade_entry() -> Result<()> {
    check_item(3, item::EON_MAIL, Mail)
}

#[test]
fn mail_in_the_last_slot_prevents_trade_entry() -> Result<()> {
    check_item(6, item::MIRAGE_MAIL, Mail)
}

#[test]
fn an_ordinary_item_in_the_last_slot_permits_trade_entry() -> Result<()> {
    check_item(6, item::LEFTOVERS, Ready)
}

#[test]
fn an_empty_item_slot_permits_trade_entry() -> Result<()> {
    check_item(6, item::NO_ITEM, Ready)
}

#[test]
fn mail_on_the_other_console_also_stops_entry() -> Result<()> {
    let club = CableClub::check(
        TradeCenter,
        LinkRequest::new(TradeCenter).party(mon(EEVEE, [SPLASH]).item(item::FLOWER_MAIL)),
    )?;
    assert_eq!(club.status(Opponent), Mail);
    assert_eq!(club.status(Player), Waiting);
    assert!(club.bytes.is_empty());
    Ok(())
}

#[test]
fn the_colosseum_permits_a_party_with_mail() -> Result<()> {
    both(
        Colosseum,
        LinkRequest::new(Colosseum).party(mon(EEVEE, [SPLASH]).item(item::FLOWER_MAIL)),
        Ready,
    )
}
