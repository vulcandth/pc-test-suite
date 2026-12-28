//! Run both consoles through the game menus, the serial interrupts and the end of each turn.
use super::{Console, LinkAction, LinkByte, LinkExchange, LinkRandom, cable::Cable};
use crate::{
    Action, Emulator, Hit, Outcome, Side, State,
    emulator::{FRAME, RETURN},
    messages::{self, TextBox},
    turn,
};
use anyhow::{Context, Result, bail, ensure};
use std::{collections::VecDeque, fmt::Write};
use vibe_emu_core::gameboy::{Breakpoint, RunStop};

const POINTS: &[&str] = &[
    "BattleTurn",
    "ExitBattle",
    "ExitLinkCommunications",
    "Crash",
    "AddLastBattleToLinkRecord",
    "WaitPressAorB_BlinkCursor",
    "PrepareForLinkTransfers",
    "LinkBattleSendReceiveAction",
    "_BattleRandom",
    "BattleMenu.loop",
    "DoMenuJoypadLoop",
    "MoveSelectionScreen.place_textbox_start_over",
    "ForcePickSwitchMonInBattle",
    "PrintTextboxText",
    "_AbilityVWF",
    "BattleTurn.do_move",
    "HandleBetweenTurnEffects",
    "TakeDamage",
    "UpdateHPBarBattleHuds",
    "RestoreHP",
    "BattleCommand_applydamage.damage_taken",
];

pub(super) enum Plan {
    Open(Option<[u8; 10]>),
    Play {
        action: Action,
        slot: Option<u8>,
        replacements: VecDeque<u8>,
    },
    Finish(Outcome),
}

impl Plan {
    pub fn select(
        emu: &mut Emulator,
        state: &State,
        action: Action,
        replacements: VecDeque<u8>,
    ) -> Result<Self> {
        let slot = validate(emu, state, action)?;
        emu.jump("BattleTurn")?;
        Ok(Self::Play {
            action,
            slot,
            replacements,
        })
    }
}

pub(super) fn validate(emu: &mut Emulator, state: &State, action: Action) -> Result<Option<u8>> {
    ensure!(
        matches!(
            action,
            Action::Move(_) | Action::Continue | Action::Switch(_) | Action::Forfeit
        ),
        "invalid link action {action:?}. Select a move, switch, Continue or Forfeit"
    );
    let previous = emu.byte("hBattleTurn")?;
    let slot = turn::validate(emu, state, Side::Player, action)?;
    emu.set("hBattleTurn", previous)?;
    Ok(slot)
}

#[derive(Default)]
pub(super) struct Events {
    pub exchanges: Vec<LinkExchange>,
    pub rolls: Vec<u8>,
    pub hits: Vec<Hit>,
    pub first: Option<Side>,
}

struct Runner<'a> {
    console: &'a mut Console,
    plan: Plan,
    start: u64,
    points: Vec<Breakpoint>,
    text: Option<TextBox>,
    selected: bool,
    picked_move: bool,
    record_pending: bool,
    hits: turn::Hits,
    events: Events,
    outcome: Option<Outcome>,
}

impl<'a> Runner<'a> {
    fn new(console: &'a mut Console, plan: Plan) -> Result<Self> {
        let emu = &mut console.emu;
        let mut points = POINTS
            .iter()
            .map(|name| emu.breakpoint(name))
            .collect::<Result<Vec<_>>>()?;
        points.push(RETURN);
        if !matches!(plan, Plan::Open(_)) {
            // Move past the BattleTurn or ExitBattle breakpoint.
            emu.gb.step();
        }
        Ok(Self {
            start: emu.gb.elapsed_dots(),
            console,
            plan,
            points,
            text: None,
            selected: false,
            picked_move: false,
            record_pending: false,
            hits: turn::Hits::default(),
            events: Events::default(),
            outcome: None,
        })
    }

    fn elapsed(&self) -> u64 {
        self.console.emu.gb.elapsed_dots() - self.start
    }

    // Stop on the next instruction of an active serial transfer.
    fn advance(&mut self, budget: u64) -> Result<()> {
        let points = self.text.as_ref().map_or(&self.points[..], TextBox::points);
        let Console { emu, trace } = &mut self.console;
        let result = emu.gb.run_until(budget, points);
        let hit = match result.stop {
            RunStop::Frame => {
                trace.displayed(emu);
                return Ok(());
            }
            RunStop::Budget | RunStop::Serial if result.dots > 0 => return Ok(()),
            RunStop::Breakpoint(hit) => hit,
            other => bail!("link emulator stopped at {} ({other:?})", emu.location()),
        };
        if let Some(text) = &mut self.text {
            if text.update(emu, hit, trace)? {
                self.text = None;
            } else {
                emu.gb.step();
            }
            return Ok(());
        }
        ensure!(hit != RETURN, "link routine returned unexpectedly");
        if self.points.len() > POINTS.len() + 1 && self.points.last() == Some(&hit) {
            self.points.pop();
            let exchange = LinkExchange {
                sent: LinkAction::decode(emu.byte("wLinkBattleSentAction")?),
                received: LinkAction::decode(emu.byte("wBattleAction")?),
            };
            writeln!(trace.log, "Link action: {exchange:?}")?;
            self.events.exchanges.push(exchange);
            // Check other hooks at the return address.
            return Ok(());
        }
        let name = POINTS
            .iter()
            .zip(&self.points)
            .find_map(|(&name, &p)| (p == hit).then_some(name))
            .context("unknown link breakpoint")?;
        match name {
            "Crash" => bail!(
                "game crash in link battle, code {}",
                emu.gb.inspect().cpu().a
            ),
            "BattleTurn" => {
                ensure!(
                    !matches!(self.plan, Plan::Finish(_)),
                    "game returned to the turn menu after battle"
                );
                self.outcome = Some(Outcome::InProgress);
                return Ok(());
            }
            "ExitBattle" => {
                ensure!(
                    matches!(self.plan, Plan::Play { .. }),
                    "unexpected link battle exit"
                );
                self.outcome = Some(match emu.byte("wBattleResult")? & 0xf {
                    0 => Outcome::Won,
                    1 => Outcome::Lost,
                    2 => Outcome::Draw,
                    n => bail!("unexpected link result {n}"),
                });
                return Ok(());
            }
            "ExitLinkCommunications" => {
                let Plan::Finish(result) = self.plan else {
                    bail!("cable room closed before the battle ended")
                };
                self.outcome = Some(result);
                return Ok(());
            }
            "AddLastBattleToLinkRecord" => {
                trace.checkpoint(emu, "link-result.png");
                self.record_pending = true;
            }
            "WaitPressAorB_BlinkCursor" => {
                if std::mem::take(&mut self.record_pending) {
                    trace.display_checkpoint(emu, "link-record.png");
                }
            }
            "PrepareForLinkTransfers" => {
                // Only the clock source gets a supplied sequence. The other game
                // must receive it with Serial_ExchangeBytes and Link_CopyRandomNumbers.
                if let Plan::Open(Some(values)) = self.plan {
                    emu.write("wLinkBattleRNs", &values)?;
                }
            }
            "LinkBattleSendReceiveAction" => {
                ensure!(
                    self.points.len() == POINTS.len() + 1,
                    "nested link exchange"
                );
                self.points.push(emu.caller()?);
            }
            "_BattleRandom" => {
                let stream = LinkRandom::read(emu)?;
                let value = *stream
                    .values
                    .get(usize::from(stream.index))
                    .context("invalid link random index")?;
                self.events.rolls.push(value);
                writeln!(
                    trace.log,
                    "Link random: position {}, value {value}",
                    stream.index
                )?;
            }
            "PrintTextboxText" => {
                self.text = Some(TextBox::begin(emu)?);
                return Ok(());
            }
            "_AbilityVWF" => messages::ability(emu, trace)?,
            "BattleMenu.loop" => {
                let Plan::Play { action, .. } = self.plan else {
                    bail!("unexpected link menu")
                };
                ensure!(
                    !self.selected && action != Action::Continue,
                    "unexpected link choice for {action:?}"
                );
                self.selected = true;
                if action == Action::Forfeit {
                    trace.checkpoint(emu, "forfeit.png");
                    return emu.jump("BattleMenu_Run");
                }
                return turn::select_fight(emu, action);
            }
            "DoMenuJoypadLoop" => {
                let Plan::Play {
                    slot: Some(slot), ..
                } = self.plan
                else {
                    bail!("unexpected move menu")
                };
                ensure!(
                    self.selected && !self.picked_move,
                    "unexpected second move menu"
                );
                self.picked_move = true;
                return turn::select_move(emu, slot);
            }
            "MoveSelectionScreen.place_textbox_start_over" => bail!("game rejected link move"),
            "ForcePickSwitchMonInBattle" => {
                let choice = match &mut self.plan {
                    Plan::Play { replacements, .. } => replacements.pop_front(),
                    _ => None,
                };
                let slot = turn::replacement_slot(emu, Side::Player, choice)?;
                writeln!(trace.log, "Link replacement: slot {slot}")?;
                trace.checkpoint(emu, "next-member.png");
                emu.set("wCurPartyMon", slot - 1)?;
                // GetPlayerSwitchTarget now sends the selected slot to the peer.
                return emu.ret(0, 0);
            }
            "BattleTurn.do_move" => {
                let side = if emu.byte("hBattleTurn")? == 0 {
                    Side::Player
                } else {
                    Side::Opponent
                };
                if self.events.first.is_some() {
                    trace.checkpoint(emu, "after-first.png");
                } else {
                    self.events.first = Some(side);
                }
            }
            "HandleBetweenTurnEffects" => trace.checkpoint(emu, "before-residual.png"),
            "TakeDamage" => self.hits.begin(emu)?,
            "UpdateHPBarBattleHuds" => self.hits.hp_bar(emu)?,
            "RestoreHP" => self.hits.before_recovery(emu, trace)?,
            "BattleCommand_applydamage.damage_taken" => self.hits.end(emu, trace)?,
            _ => unreachable!(),
        }
        emu.gb.step();
        Ok(())
    }

    fn finish(mut self) -> Result<(Outcome, Events)> {
        let outcome = self.outcome.context("no result from the link console")?;
        if let Plan::Play {
            action,
            slot,
            replacements,
        } = self.plan
        {
            ensure!(
                self.selected == (action != Action::Continue),
                "unused link action {action:?}"
            );
            ensure!(
                self.picked_move == slot.is_some(),
                "unused link move {slot:?}"
            );
            ensure!(
                replacements.is_empty(),
                "unused link replacement {replacements:?}"
            );
            ensure!(
                !self.events.exchanges.is_empty(),
                "turn ended without a cable exchange"
            );
        }
        ensure!(
            self.points.len() == POINTS.len() + 1,
            "incomplete link exchange"
        );
        self.events.hits = self.hits.finish()?;
        Ok((outcome, self.events))
    }
}

// Keep both machines on the same dot clock until each reaches the next
// decision. A stopped console waits for its partner. Neither can run forever.
pub(super) fn run(
    [clock, peer]: &mut [Console; 2],
    [a, b]: [Plan; 2],
    frames: u32,
    bytes: &mut Vec<LinkByte>,
) -> Result<[(Outcome, Events); 2]> {
    let mut cable = Cable::connect(&mut clock.emu, &mut peer.emu);
    let mut first = Runner::new(clock, a)?;
    let mut second = Runner::new(peer, b)?;
    let limit = u64::from(frames) * FRAME;
    let result = (|| -> Result<()> {
        while first.outcome.is_none() || second.outcome.is_none() {
            let elapsed = first.elapsed().max(second.elapsed());
            ensure!(
                elapsed < limit,
                "link battle timed out after {frames} frame{}",
                if frames == 1 { "" } else { "s" }
            );
            // A serial transfer stops run_until earlier than this time slice.
            const SLICE: u64 = 512;
            let target = if first.outcome.is_some() {
                second.elapsed() + SLICE
            } else {
                first
                    .advance(SLICE.min(limit - elapsed))
                    .context("player console")?;
                first.elapsed()
            };
            while second.outcome.is_none() && second.elapsed() < target.min(limit) {
                second
                    .advance(target.min(limit) - second.elapsed())
                    .context("opponent console")?;
            }
            cable.poll(&first.console.emu, &mut second.console.emu)?;
        }
        ensure!(
            cable.idle(),
            "serial byte still in progress at the end of a link phase"
        );
        Ok(())
    })();
    *bytes = cable.bytes;
    for runner in [&mut first, &mut second] {
        let log = &mut runner.console.trace.log;
        writeln!(
            log,
            "Link bytes: {} transfers (player / opponent)",
            bytes.len()
        )?;
        for row in bytes.chunks(16) {
            for byte in row {
                write!(log, " {:02x}/", byte.player)?;
                if let Some(reply) = byte.opponent {
                    write!(log, "{reply:02x}")?;
                } else {
                    log.push_str("--");
                }
            }
            log.push('\n');
        }
    }
    result.with_context(|| {
        format!(
            "{} cable bytes. Player at {}. Opponent at {}",
            bytes.len(),
            first.console.emu.location(),
            second.console.emu.location()
        )
    })?;
    Ok([first.finish()?, second.finish()?])
}
