//! Both consoles run the Trade Center. The party fixtures also work in link battles.
mod confirmation;
mod eligibility;
mod evolution;
mod parties;
mod records;
mod sessions;
mod summary;

use super::{both_sides, *};
use TradeDecision::{Accept, Back, Cancel};

const CANCELED: &str = "Too bad! The trade was canceled!";
const COMPLETED: &str = "Trade completed!";

fn pair() -> Result<LinkTrade> {
    LinkTrade::new(mon(EEVEE, [TACKLE]), mon(PIKACHU, [THUNDERBOLT]))
}

fn start_trade(side: Side, user: impl Into<Team>, other: impl Into<Team>) -> Result<LinkTrade> {
    match side {
        Player => LinkTrade::new(user, other),
        Opponent => LinkTrade::new(other, user),
    }
}

// Check the party records on the cartridge and the new copy on its partner.
fn synced(game: &LinkTrade) -> Result<()> {
    for side in [Player, Opponent] {
        let count = game.count(side, Player)?;
        assert_eq!(game.count(side.other(), Opponent)?, count);
        for slot in 1..=count {
            assert_eq!(
                game.party(side.other(), Opponent, slot)?,
                game.party(side, Player, slot)?,
                "{side:?} slot {slot}"
            );
        }
    }
    Ok(())
}
