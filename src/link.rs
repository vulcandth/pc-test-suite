//! Two consoles with separate cartridges, local inputs and one serial cable.
mod cable;
mod club;
pub use club::{CableClub, LinkRequest, LinkStatus};
mod runner;
mod setup;
mod trade;
pub use trade::{
    LinkTrade, LinkTradeBuilder, TradeDecision, TradeExchange, TradeMon, TradeResult, TradeSignal,
    TradeView,
};

/// The link mode numbers are part of the game's serial protocol.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum LinkRoom {
    TradeCenter = 2,
    Colosseum = 3,
}

pub use cable::LinkByte;
pub use setup::LinkBattleBuilder;

use crate::{
    Action, Emulator, Hit, Member, Messages, Outcome, Side, State, Team,
    artifacts::{self, Trace},
    state,
};
use anyhow::{Result, ensure};
use runner::{Events, Plan};
use std::{
    collections::VecDeque,
    path::{Path, PathBuf},
};

const SIDES: [Side; 2] = [Side::Player, Side::Opponent];

/// A decoded action from LinkBattleSendReceiveAction. Slots start at 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkAction {
    Move(u8),
    Switch(u8),
    Struggle,
    Forfeit,
    Unknown(u8),
}

impl LinkAction {
    fn decode(value: u8) -> Self {
        match value {
            0..=3 => Self::Move(value + 1),
            4..=9 => Self::Switch(value - 3),
            13 => Self::Struggle,
            14 => Self::Forfeit,
            other => Self::Unknown(other),
        }
    }
}

/// The sent and received values in the game after one exchange.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LinkExchange {
    pub sent: LinkAction,
    pub received: LinkAction,
}

/// Battle counters in the memory of one cartridge.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct LinkScore {
    pub wins: u16,
    pub losses: u16,
    pub draws: u16,
}

impl LinkScore {
    fn read(emu: &Emulator, prefix: &str) -> Result<Self> {
        Ok(Self {
            wins: emu.word(&format!("{prefix}Wins"))?,
            losses: emu.word(&format!("{prefix}Losses"))?,
            draws: emu.word(&format!("{prefix}Draws"))?,
        })
    }
}

/// The shared random sequence and the position of the next byte.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LinkRandom {
    pub values: [u8; 10],
    pub index: u8,
}

impl LinkRandom {
    fn read(emu: &Emulator) -> Result<Self> {
        Ok(Self {
            values: emu.read("wLinkBattleRNs")?,
            index: emu.byte("wLinkBattleRNCount")?,
        })
    }
}

/// One console's view. The local team is always the player in this record.
#[derive(Clone, Debug)]
pub struct LinkView {
    pub before: State,
    pub after: State,
    pub first: Option<Side>,
    pub hits: Vec<Hit>,
    pub messages: Messages,
    pub exchanges: Vec<LinkExchange>,
    pub rolls: Vec<u8>,
    pub random: LinkRandom,
}

/// Both views of one turn and the actual bytes on the cable.
#[derive(Clone, Debug)]
pub struct LinkTurn {
    views: [LinkView; 2],
    pub bytes: Vec<LinkByte>,
}

impl LinkTurn {
    /// Get the view from the selected console.
    pub fn view(&self, console: Side) -> &LinkView {
        &self.views[console as usize]
    }

    /// Compare the active records, the field, both results and the random sequence.
    #[track_caller]
    pub fn assert_synced(&self) {
        let [a, b] = &self.views;
        // Show the two ability names before a full record comparison.
        assert_eq!(
            a.after.player.ability, b.after.opponent.ability,
            "player ability differs between consoles"
        );
        assert_eq!(
            a.after.opponent.ability, b.after.player.ability,
            "opponent ability differs between consoles"
        );
        assert_eq!(
            a.after.player, b.after.opponent,
            "player record differs between consoles"
        );
        assert_eq!(
            a.after.opponent, b.after.player,
            "opponent record differs between consoles"
        );
        assert_eq!(
            (
                a.after.weather,
                a.after.weather_turns,
                a.after.trick_room,
                a.after.turns
            ),
            (
                b.after.weather,
                b.after.weather_turns,
                b.after.trick_room,
                b.after.turns
            ),
            "field differs between consoles"
        );
        assert_eq!(
            a.exchanges.len(),
            b.exchanges.len(),
            "different numbers of link exchanges"
        );
        for (i, (x, y)) in a.exchanges.iter().zip(&b.exchanges).enumerate() {
            assert_eq!(
                (x.sent, x.received),
                (y.received, y.sent),
                "different actions at link exchange {}",
                i + 1
            );
        }
        let expected = match a.after.outcome {
            Outcome::Won => Outcome::Lost,
            Outcome::Lost => Outcome::Won,
            other => other,
        };
        assert_eq!(b.after.outcome, expected, "incompatible link results");
        assert_eq!(
            a.rolls, b.rolls,
            "different random values used in this turn"
        );
        assert_eq!(
            a.random, b.random,
            "different random sequence after this turn"
        );
    }
}

struct Console {
    emu: Emulator,
    trace: Trace,
}

/// Two games in the Colosseum. Player supplies the clock. Opponent receives it.
pub struct LinkBattle {
    consoles: [Console; 2],
    states: [State; 2],
    opening: Vec<LinkByte>,
    root: PathBuf,
    frames: u32,
    number: u32,
    failed: bool,
    finished: bool,
    replacements: [VecDeque<u8>; 2],
}

impl LinkBattle {
    pub fn builder(player: impl Into<Team>, opponent: impl Into<Team>) -> LinkBattleBuilder {
        LinkBattleBuilder::new([player.into(), opponent.into()])
    }

    pub fn new(player: impl Into<Team>, opponent: impl Into<Team>) -> Result<Self> {
        Self::builder(player, opponent).start()
    }

    /// Get the state at the last turn boundary. Each local team is the player.
    pub fn state(&self, console: Side) -> State {
        self.states[console as usize]
    }

    pub fn emulator(&self, console: Side) -> &Emulator {
        &self.consoles[console as usize].emu
    }

    /// Get one party record. Use Player for the local party and Opponent for its copy of the other team.
    pub fn party(&self, console: Side, team: Side, slot: u8) -> Result<Member> {
        state::party(self.emulator(console), team, slot)
    }

    pub fn random(&self, console: Side) -> Result<LinkRandom> {
        LinkRandom::read(self.emulator(console))
    }

    /// Read the total link score. The game updates the counters during finish.
    pub fn score(&self, console: Side) -> Result<LinkScore> {
        LinkScore::read(self.emulator(console), "sLinkBattle")
    }

    /// Read the other trainer's ID and the score for that trainer after one battle.
    pub fn record(&self, console: Side) -> Result<(u16, LinkScore)> {
        let emu = self.emulator(console);
        Ok((
            emu.word("sLinkBattleRecord1ID")?,
            LinkScore::read(emu, "sLinkBattleRecord1")?,
        ))
    }

    pub fn messages(&self, console: Side) -> &Messages {
        &self.consoles[console as usize].trace.messages
    }

    pub fn transcript(&self, console: Side) -> &str {
        &self.consoles[console as usize].trace.transcript
    }

    /// The serial transfers from the start of the party exchange to turn one.
    pub fn opening_bytes(&self) -> &[LinkByte] {
        &self.opening
    }

    /// Check a local choice on a copy. The game and the cable keep their state.
    pub fn check_action(&self, console: Side, action: impl Into<Action>) -> Result<()> {
        self.active()?;
        runner::validate(
            &mut self.emulator(console).fork()?,
            &self.state(console),
            action.into(),
        )?;
        Ok(())
    }

    /// Set the next local replacement. Otherwise the first available member enters.
    pub fn replace(&mut self, console: Side, slot: u8) -> &mut Self {
        self.replacements[console as usize].push_back(slot);
        self
    }

    fn active(&self) -> Result<()> {
        ensure!(
            !self.failed
                && !self.finished
                && self.states.iter().all(|s| s.outcome == Outcome::InProgress),
            "link battle is no longer active"
        );
        Ok(())
    }

    /// Select one local action on each console. The game exchanges the two choices.
    pub fn turn(
        &mut self,
        player: impl Into<Action>,
        opponent: impl Into<Action>,
    ) -> Result<LinkTurn> {
        self.active()?;
        let actions = [player.into(), opponent.into()];
        self.number += 1;
        for (c, local) in self.consoles.iter_mut().zip(actions) {
            c.trace.start_turn(&c.emu, self.number);
            c.trace.log.push_str(&format!(
                "Turn {}: {:?} vs {:?}. Local action {local:?}\n",
                self.number, actions[0], actions[1]
            ));
        }
        self.play(actions).map_err(|e| self.report(e))
    }

    fn play(&mut self, actions: [Action; 2]) -> Result<LinkTurn> {
        let mut select = |i: usize| {
            Plan::select(
                &mut self.consoles[i].emu,
                &self.states[i],
                actions[i],
                std::mem::take(&mut self.replacements[i]),
            )
        };
        let plans = [select(0)?, select(1)?];
        let mut bytes = Vec::new();
        let [first, second] = runner::run(&mut self.consoles, plans, self.frames, &mut bytes)?;
        let mut record = |i: usize, (outcome, events): (Outcome, Events)| -> Result<LinkView> {
            let c = &mut self.consoles[i];
            let before = self.states[i];
            let after = State::read(&c.emu, outcome)?;
            let random = LinkRandom::read(&c.emu)?;
            c.trace
                .log
                .push_str(&format!("After: {after:?}\nNext random: {random:?}\n"));
            self.states[i] = after;
            Ok(LinkView {
                before,
                after,
                random,
                first: events.first,
                hits: events.hits,
                messages: c.trace.messages.clone(),
                exchanges: events.exchanges,
                rolls: events.rolls,
            })
        };
        Ok(LinkTurn {
            views: [record(0, first)?, record(1, second)?],
            bytes,
        })
    }

    /// Run the result display and the game cleanup on both consoles.
    pub fn finish(&mut self) -> Result<()> {
        ensure!(
            !self.failed
                && !self.finished
                && self.states.iter().all(|s| s.outcome != Outcome::InProgress),
            "finish requires a completed link battle"
        );
        for (c, state) in self.consoles.iter_mut().zip(self.states) {
            c.trace.start_messages("Finish");
            c.trace.checkpoint(
                &c.emu,
                match state.outcome {
                    Outcome::Won => "victory.png",
                    Outcome::Lost => "loss.png",
                    _ => "draw.png",
                },
            );
        }
        let plans = self.states.map(|s| Plan::Finish(s.outcome));
        runner::run(&mut self.consoles, plans, self.frames, &mut Vec::new())
            .map_err(|e| self.report(e))?;
        for side in SIDES {
            let score = self.score(side);
            let record = self.record(side);
            let log = &mut self.consoles[side as usize].trace.log;
            log.push_str("Link cleanup complete\n");
            if let Ok(total) = score {
                log.push_str(&format!("Link score: {total:?}\n"));
            }
            if let Ok((id, row)) = record {
                log.push_str(&format!("Link record: trainer {id:#06x}, {row:?}\n"));
            }
        }
        self.finished = true;
        Ok(())
    }

    fn report(&mut self, error: anyhow::Error) -> anyhow::Error {
        self.failed = true;
        let note = capture(&self.consoles, &self.root, &format!("{error:#}"));
        error.context(note)
    }
}

fn capture(units: &[Console; 2], root: &Path, reason: &str) -> String {
    SIDES
        .into_iter()
        .zip(units)
        .map(|(side, c)| {
            let note = artifacts::capture(
                &c.emu,
                root,
                &c.trace,
                &format!("{side:?} console. {reason}"),
            );
            format!("{side:?} console. {note}")
        })
        .collect::<Vec<_>>()
        .join("\n")
}

impl Drop for LinkBattle {
    fn drop(&mut self) {
        if !self.failed && std::thread::panicking() {
            eprintln!(
                "{}",
                capture(&self.consoles, &self.root, &artifacts::panic_reason())
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slot_numbers_are_one_based() {
        for slot in 1..=4 {
            assert_eq!(LinkAction::decode(slot - 1), LinkAction::Move(slot));
        }
        for slot in 1..=6 {
            assert_eq!(LinkAction::decode(slot + 3), LinkAction::Switch(slot));
        }
    }

    #[test]
    fn special_actions_are_not_team_slots() {
        assert_eq!(LinkAction::decode(13), LinkAction::Struggle);
        assert_eq!(LinkAction::decode(14), LinkAction::Forfeit);
        for code in [10, 11, 12, 15, 0xff] {
            assert_eq!(LinkAction::decode(code), LinkAction::Unknown(code));
        }
    }
}
