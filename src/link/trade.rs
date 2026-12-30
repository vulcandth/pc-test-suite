//! Run the Trade Center on two cartridges. Slot numbers start at one.
mod runner;

use super::{
    Console, LinkByte, LinkRoom, SIDES, capture,
    setup::{Cache, Connected, LinkBuilder},
};
use crate::{Emulator, Member, Messages, Side, Team, artifacts, messages, state};
use anyhow::{Result, ensure};
use runner::Plan;
use std::{fmt::Write, ops::Deref, path::PathBuf};

/// One party member with its original trainer and persistent data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TradeMon {
    pub member: Member,
    pub trainer_id: u16,
    pub trainer: String,
    pub nickname: String,
    pub experience: u32,
    pub dvs: [u8; 3],
    pub evs: [u8; 6],
    pub personality: [u8; 2],
    /// For an Egg this is the number of hatch cycles.
    pub happiness: u8,
    pub caught: [u8; 3],
}

impl Deref for TradeMon {
    type Target = Member;

    fn deref(&self) -> &Member {
        &self.member
    }
}

impl TradeMon {
    fn read(emu: &Emulator, team: Side, slot: u8) -> Result<Self> {
        let member = state::party(emu, team, slot)?;
        let field = |suffix: &str| format!("{}Mon{slot}{suffix}", team.names().2);
        let name = |s: &[u8]| messages::decode(s.split(|b| *b == 0x53).next().unwrap_or_default());
        let [a, b, c] = emu.read(&field("Exp"))?;
        Ok(Self {
            member,
            trainer_id: emu.word(&field("ID"))?,
            trainer: name(&emu.read::<8>(&field("OT"))?),
            nickname: name(&emu.read::<11>(&field("Nickname"))?),
            experience: u32::from_be_bytes([0, a, b, c]),
            dvs: emu.read(&field("DVs"))?,
            evs: emu.read(&field("EVs"))?,
            personality: emu.read(&field("Personality"))?,
            happiness: emu.byte(&field("Happiness"))?,
            caught: emu.read(&field("CaughtData"))?,
        })
    }
}

/// Select Trade, select Cancel, or press B at the final prompt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TradeDecision {
    Accept,
    Cancel,
    Back,
}

/// The meaning of a four-bit value depends on the phase of the trade.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TradeSignal {
    Offer(u8),
    Accept,
    Cancel,
    Check(u8),
    Quit,
}

/// Values read from the game after one serial exchange.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TradeExchange {
    pub sent: TradeSignal,
    pub received: TradeSignal,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct TradeView {
    pub exchanges: Vec<TradeExchange>,
    pub summary: Option<Member>,
    /// The game rejected the offer before it asked for confirmation.
    pub refused: bool,
    /// The game called SaveAfterLinkTrade and returned to the party screen.
    pub saved: bool,
    pub messages: Messages,
}

#[derive(Debug, Clone)]
pub struct TradeResult {
    views: [TradeView; 2],
    pub bytes: Vec<LinkByte>,
}

impl TradeResult {
    pub fn view(&self, console: Side) -> &TradeView {
        &self.views[console as usize]
    }

    pub fn completed(&self) -> bool {
        self.views.iter().all(|v| v.saved)
    }

    /// Check each acknowledgement from the other console.
    #[track_caller]
    pub fn assert_synced(&self) {
        let [a, b] = &self.views;
        assert_eq!(a.saved, b.saved, "only one console saved");
        assert_eq!(
            a.exchanges.len(),
            b.exchanges.len(),
            "different exchange counts"
        );
        for (x, y) in a.exchanges.iter().zip(&b.exchanges) {
            assert_eq!(x.sent, y.received, "opponent received a different value");
            assert_eq!(x.received, y.sent, "player received a different value");
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TradeCenter;

pub type LinkTradeBuilder = LinkBuilder<TradeCenter>;

impl LinkTradeBuilder {
    /// Wait for both games to display the parties after the initial exchange.
    pub fn start(self) -> Result<LinkTrade> {
        static RECENT: Cache<TradeCenter> = Cache::new();
        let Connected {
            consoles,
            bytes,
            frames,
            root,
        } = self.connect(LinkRoom::TradeCenter, &RECENT, |units, settings, bytes| {
            runner::run(units, [Plan::Open; 2], settings.frames, bytes)?;
            Ok(())
        })?;
        Ok(LinkTrade {
            consoles,
            opening: bytes,
            frames,
            root,
            failed: false,
            finished: false,
            number: 0,
        })
    }
}

/// Two players in the Trade Center. Player supplies the internal clock.
pub struct LinkTrade {
    consoles: [Console; 2],
    opening: Vec<LinkByte>,
    frames: u32,
    root: PathBuf,
    failed: bool,
    finished: bool,
    number: u32,
}

impl LinkTrade {
    pub fn builder(player: impl Into<Team>, opponent: impl Into<Team>) -> LinkTradeBuilder {
        LinkBuilder::for_room([player.into(), opponent.into()], TradeCenter, 5400)
    }

    pub fn new(player: impl Into<Team>, opponent: impl Into<Team>) -> Result<Self> {
        Self::builder(player, opponent).start()
    }

    pub fn emulator(&self, console: Side) -> &Emulator {
        &self.consoles[console as usize].emu
    }

    /// Get the Pokédex flags for one species and form on the selected console.
    pub fn registration(
        &self,
        console: Side,
        species: crate::Species,
        form: u8,
    ) -> Result<crate::Registration> {
        crate::capture::registration(self.emulator(console), species, form)
    }

    pub fn opening_bytes(&self) -> &[LinkByte] {
        &self.opening
    }

    /// Player is the local party. Opponent is the copy from the cable.
    pub fn party(&self, console: Side, team: Side, slot: u8) -> Result<TradeMon> {
        TradeMon::read(self.emulator(console), team, slot)
    }

    pub fn count(&self, console: Side, team: Side) -> Result<u8> {
        self.emulator(console)
            .byte(&format!("{}Count", team.names().2))
    }

    /// Load the primary save on a separate copy. Keep both live clocks unchanged.
    pub fn saved(&self, console: Side, slot: u8) -> Result<TradeMon> {
        self.load(console, slot, "LoadPokemonData")
    }

    /// Load the backup save on a separate copy.
    pub fn backup(&self, console: Side, slot: u8) -> Result<TradeMon> {
        self.load(console, slot, "LoadBackupPokemonData")
    }

    fn load(&self, console: Side, slot: u8, label: &str) -> Result<TradeMon> {
        let mut copy = self.emulator(console).fork()?;
        copy.set("wPartyCount", 0)?;
        copy.call(label)?;
        TradeMon::read(&copy, Side::Player, slot)
    }

    /// Get the text from the most recent action.
    pub fn messages(&self, console: Side) -> &Messages {
        &self.consoles[console as usize].trace.messages
    }

    /// Get the text from all actions in this session.
    pub fn transcript(&self, console: Side) -> &str {
        &self.consoles[console as usize].trace.transcript
    }

    /// Both players select Trade. Require both games to save and return.
    pub fn trade(&mut self, player: u8, opponent: u8) -> Result<TradeResult> {
        let result = self.offer(
            player,
            opponent,
            TradeDecision::Accept,
            TradeDecision::Accept,
        )?;
        if !result.completed() {
            return Err(self.report(anyhow::anyhow!(
                "trade did not complete: {:?}",
                result.views
            )));
        }
        Ok(result)
    }

    /// Select one slot per player and choose both responses to the trade prompt.
    /// Use this method when the game can reject the offer.
    pub fn offer(
        &mut self,
        player: u8,
        opponent: u8,
        first: TradeDecision,
        second: TradeDecision,
    ) -> Result<TradeResult> {
        self.act([Plan::Offer(player, first), Plan::Offer(opponent, second)])
    }

    /// Open and close a summary page while the other console waits.
    /// The game copies the selected member to its summary buffer.
    pub fn summary(&mut self, console: Side, team: Side, slot: u8) -> Result<Member> {
        self.read_summary(console, team, slot, false)
    }

    /// Press Down once on the summary page. The last page must stay open.
    pub fn next_summary(&mut self, console: Side, team: Side, slot: u8) -> Result<Member> {
        self.read_summary(console, team, slot, true)
    }

    fn read_summary(&mut self, console: Side, team: Side, slot: u8, next: bool) -> Result<Member> {
        let count = self.count(console, team)?;
        ensure!(
            (1..=count).contains(&slot),
            "{team:?} slot {slot} outside 1..={count}"
        );
        let mut plans = [Plan::Open; 2];
        plans[console as usize] = Plan::Summary { team, slot, next };
        let result = self.act(plans)?;
        result
            .view(console)
            .summary
            .ok_or_else(|| self.report(anyhow::anyhow!("summary screen did not open")))
    }

    /// Both players press B before they send the selected slots.
    pub fn withdraw(&mut self, player: u8, opponent: u8) -> Result<TradeResult> {
        self.act([Plan::Withdraw(player), Plan::Withdraw(opponent)])
    }

    /// One player selects Cancel on the party screen while the partner offers a member.
    /// Move the cursor back to the local party if the partner wants to stay.
    pub fn request_exit(&mut self, console: Side, partner_slot: u8) -> Result<TradeResult> {
        let mut plans = [Plan::Offer(partner_slot, TradeDecision::Accept); 2];
        plans[console as usize] = Plan::RequestExit;
        self.act(plans)
    }

    /// Both players select Cancel on the party screen to close the connection.
    pub fn finish(&mut self) -> Result<TradeResult> {
        let result = self.act([Plan::Finish; 2])?;
        self.finished = true;
        Ok(result)
    }

    fn act(&mut self, plans: [Plan; 2]) -> Result<TradeResult> {
        ensure!(!self.finished && !self.failed, "trade session is closed");
        for (side, plan) in SIDES.into_iter().zip(plans) {
            if let Plan::Offer(slot, _) | Plan::Withdraw(slot) = plan {
                let count = self.count(side, Side::Player)?;
                ensure!(
                    (1..=count).contains(&slot),
                    "{side:?} slot {slot} outside 1..={count}"
                );
            }
        }
        self.number += 1;
        for (console, plan) in self.consoles.iter_mut().zip(plans) {
            let title = format!("Trade #{}: {plan:?}", self.number);
            if matches!(plan, Plan::Finish) {
                // Keep the preceding trade images for assertions after the exit.
                console.trace.start_messages(&title);
                console.trace.checkpoint(&console.emu, "trade-exit.png");
            } else {
                console.trace.start_phase(&console.emu, &title);
            }
            writeln!(console.trace.log, "{title}")?;
            if let Plan::Offer(slot, _) = plan {
                let mon = TradeMon::read(&console.emu, Side::Player, slot)?;
                writeln!(
                    console.trace.log,
                    "Trade offer: slot {slot}, {:?}, {:?}, OT {:04x}",
                    mon.species, mon.item, mon.trainer_id
                )?;
            }
        }
        let mut bytes = Vec::new();
        let views = runner::run(&mut self.consoles, plans, self.frames, &mut bytes)
            .map_err(|e| self.report(e))?;
        Ok(TradeResult { views, bytes })
    }

    fn report(&mut self, error: anyhow::Error) -> anyhow::Error {
        self.failed = true;
        let note = capture(&self.consoles, &self.root, &format!("{error:#}"));
        error.context(note)
    }
}

impl Drop for LinkTrade {
    fn drop(&mut self) {
        if !self.failed && std::thread::panicking() {
            eprintln!(
                "{}",
                capture(&self.consoles, &self.root, &artifacts::panic_reason())
            );
        }
    }
}
