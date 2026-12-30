//! Check the standard and Faithful builds from the same revision.
//! See docs/tests.md for the command and the required game files.
use anyhow::ensure;
use pc_test_suite::{Rom, prelude::*};
use std::{env, path::PathBuf, sync::Arc};

fn room(a: &Arc<Rom>, b: &Arc<Rom>, room: LinkRoom, expected: LinkStatus) -> Result<()> {
    let club = CableClub::with_roms(room, room, [a.clone(), b.clone()])?;
    for side in [Player, Opponent] {
        assert_eq!(club.status(side), expected, "{room:?} on {side:?}");
    }
    Ok(())
}

fn trade(a: Arc<Rom>, b: Arc<Rom>) -> Result<()> {
    room(&a, &b, LinkRoom::TradeCenter, LinkStatus::Ready)?;
    let mut game = LinkTrade::builder(mon(EEVEE, [TACKLE]), mon(PIKACHU, [THUNDERBOLT]))
        .roms(a, b)
        .start()?;
    game.trade(1, 1)?.assert_synced();
    for (side, received) in [(Player, PIKACHU), (Opponent, EEVEE)] {
        assert_eq!(game.saved(side, 1)?.species, received);
        assert_eq!(game.backup(side, 1)?.species, received);
    }
    game.finish()?.assert_synced();
    Ok(())
}

fn main() -> Result<()> {
    let mut paths = env::args_os().skip(1).map(PathBuf::from);
    let Some(path) = paths.next() else {
        anyhow::bail!("Supply the Faithful .gbc path and optionally its .sym path");
    };
    let sym = paths.next().unwrap_or_else(|| path.with_extension("sym"));
    ensure!(paths.next().is_none(), "Supply at most two paths");
    let standard = Rom::configured()?;
    let faithful = Arc::new(Rom::open(path, sym)?);

    for (clock, peer) in [(&standard, &faithful), (&faithful, &standard)] {
        println!("Clock source: {}", clock.path.display());
        room(clock, clock, LinkRoom::Colosseum, LinkStatus::Ready)?;
        room(clock, peer, LinkRoom::Colosseum, LinkStatus::WrongGame)?;
        trade(clock.clone(), peer.clone())?;
    }
    println!("Both trade directions and both Colosseum checks passed.");
    Ok(())
}
