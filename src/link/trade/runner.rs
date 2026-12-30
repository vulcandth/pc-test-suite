//! Supply buttons at the game menus. The ROM handles all serial data and party changes.
use super::{TradeDecision, TradeExchange, TradeSignal, TradeView};
use crate::{
    Emulator, Member, Side,
    emulator::RETURN,
    link::{
        Console, LinkByte,
        cable::{self, Cable, Endpoint},
    },
    messages::{self, TextBox},
};
use anyhow::{Context, Result, bail, ensure};
use std::fmt::Write;
use vibe_emu_core::gameboy::{Breakpoint, Button, Buttons, FrameSource, Player};

const POINTS: &[&str] = &[
    "LinkTradePartymonMenuLoop",
    "LinkTradeMenu.TryAnims",
    "LinkTradeOTPartymonMenuLoop",
    "LinkMonSummaryScreen",
    "SummaryScreenLoop.Joypad",
    "SummaryScreenLoop.d_down",
    "SummaryScreen_InitMon",
    "LinkTrade_TradeSummaryMenu",
    "LinkTrade_TradeSummaryMenu.b_button",
    "LinkTrade_TradeSummaryMenu.try_trade",
    "LinkTrade_TradeSummaryMenu.cancel_trade",
    "LinkTradePartymonMenuCheckCancel",
    "DoMenuJoypadLoop",
    "Do2DMenuRTCJoypad",
    "LinkTrade.canceled",
    "LinkTrade.try_trade",
    "LinkTrade.finish_cancel",
    "LinkTrade.do_trade",
    "PlaceWaitingTextAndSyncAndExchangeNybble",
    "Serial_PlaceWaitingTextAndSyncAndExchangeNybble",
    "SaveAfterLinkTrade",
    "Gen2ToGen2LinkComms",
    "PlaceWholeStringInBoxAtOnce",
    "ExitLinkCommunications",
    "SerialDisconnected",
    "Crash",
];

#[derive(Clone, Copy, Debug)]
pub(super) enum Plan {
    Open,
    Offer(u8, TradeDecision),
    Withdraw(u8),
    Summary { team: Side, slot: u8, next: bool },
    RequestExit,
    Finish,
}

struct Runner<'a> {
    console: &'a mut Console,
    plan: Plan,
    points: Vec<Breakpoint>,
    start: u64,
    view: TradeView,
    text: Option<TextBox>,
    menu: Option<Button>,
    saving: bool,
    returning: bool,
    done: bool,
}

fn press(emu: &mut Emulator, button: Option<Button>) {
    let buttons = button.map_or_else(Buttons::default, |b| Buttons::default().with(b, true));
    emu.gb.set_buttons(Player::One, buttons);
}

fn message(Console { emu, trace }: &mut Console) -> Result<()> {
    let map = emu.read::<360>("wTilemap")?;
    let text = [
        messages::decode(&map[281..299]),
        messages::decode(&map[321..339]),
    ]
    .join(" ");
    if !text.trim().is_empty() {
        trace.message(
            emu.gb.frame(FrameSource::Lcd).number(),
            text.trim().to_owned(),
        );
    }
    Ok(())
}

impl<'a> Runner<'a> {
    fn new(console: &'a mut Console, plan: Plan) -> Result<Self> {
        let emu = &mut console.emu;
        press(emu, None);
        let mut points = POINTS
            .iter()
            .map(|name| emu.breakpoint(name))
            .collect::<Result<Vec<_>>>()?;
        points.push(RETURN);
        Ok(Self {
            start: emu.gb.elapsed_dots(),
            console,
            plan,
            points,
            view: TradeView::default(),
            text: None,
            menu: None,
            saving: false,
            returning: matches!(plan, Plan::Open),
            done: false,
        })
    }

    fn exchange(&mut self) -> Result<()> {
        let Console { emu, trace } = &mut self.console;
        let decode = |value| -> Result<TradeSignal> {
            Ok(match (self.view.exchanges.len(), value) {
                (0, 0..=5) => TradeSignal::Offer(value + 1),
                (0, 15) => TradeSignal::Quit,
                (1, 1) => TradeSignal::Cancel,
                (1, 2) => TradeSignal::Accept,
                (2.., 0..=2) => TradeSignal::Check(value),
                (index, _) => bail!(
                    "unexpected trade value {value:#x} in exchange {}",
                    index + 1
                ),
            })
        };
        let exchange = TradeExchange {
            sent: decode(emu.byte("wPlayerLinkAction")?)?,
            received: decode(emu.byte("wOtherPlayerLinkMode")?)?,
        };
        writeln!(trace.log, "Trade signal: {exchange:?}")?;
        self.view.exchanges.push(exchange);
        self.returning = true;
        Ok(())
    }

    fn action(&mut self, name: &str) -> Result<()> {
        let Console { emu, trace } = &mut self.console;
        match name {
            "LinkTradePartymonMenuLoop" | "LinkTradeOTPartymonMenuLoop" => {
                let local = name == "LinkTradePartymonMenuLoop";
                if self.returning && local {
                    ensure!(
                        !matches!(self.plan, Plan::Finish),
                        "other console did not exit"
                    );
                    press(emu, None);
                    self.done = true;
                    return Ok(());
                }
                let cursor = emu.byte("wMenuCursorY")?;
                let button = match self.plan {
                    Plan::Open => bail!("unexpected partner menu at entry"),
                    Plan::Finish | Plan::RequestExit => Button::Up,
                    // The list wraps from the last local slot to the first
                    // remote slot. Go up to return after the summary.
                    Plan::Summary {
                        team: Side::Opponent,
                        ..
                    } if local => Button::Down,
                    Plan::Summary {
                        team: Side::Opponent,
                        ..
                    } if self.returning => Button::Up,
                    Plan::Offer(slot, _) | Plan::Withdraw(slot) | Plan::Summary { slot, .. } => {
                        ensure!(
                            local
                                || matches!(
                                    self.plan,
                                    Plan::Summary {
                                        team: Side::Opponent,
                                        ..
                                    }
                                ),
                            "unexpected partner menu"
                        );
                        match cursor.cmp(&slot) {
                            std::cmp::Ordering::Equal => Button::A,
                            std::cmp::Ordering::Less => Button::Down,
                            std::cmp::Ordering::Greater => Button::Up,
                        }
                    }
                };
                self.menu = Some(button);
                press(emu, None);
            }
            "LinkMonSummaryScreen" => {
                ensure!(
                    matches!(self.plan, Plan::Summary { .. }),
                    "unexpected summary"
                );
                press(emu, None);
            }
            "SummaryScreen_InitMon" => {
                writeln!(
                    trace.log,
                    "Trade summary: local count {}, partner count {}, box {:#04x}, slot {}, species {}, level {}",
                    emu.byte("wPartyCount")?,
                    emu.byte("wOTPartyCount")?,
                    emu.byte("wTempMonBox")?,
                    emu.byte("wTempMonSlot")?,
                    emu.byte("wTempMonSpecies")?,
                    emu.byte("wTempMonLevel")?
                )?;
            }
            "SummaryScreenLoop.d_down" => {
                let Plan::Summary { next, .. } = &mut self.plan else {
                    bail!("unexpected summary input")
                };
                *next = false;
                press(emu, None);
            }
            "SummaryScreenLoop.Joypad" => {
                if matches!(self.plan, Plan::Summary { next: true, .. }) {
                    press(emu, Some(Button::Down));
                    return Ok(());
                }
                if self.view.summary.is_none() {
                    let member = Member::read(emu, "wTempMon")?;
                    writeln!(trace.log, "Trade summary: {member:?}")?;
                    self.view.summary = Some(member);
                    trace.display_checkpoint(emu, "trade-summary.png");
                }
                self.returning = true;
                press(emu, Some(Button::B));
            }
            "LinkTradeMenu.TryAnims" => {
                // The previous movement can have used the same button.
                if emu.byte("hJoypadDown")? == 0
                    && let Some(button) = self.menu.take()
                {
                    press(emu, Some(button));
                }
            }
            "LinkTrade_TradeSummaryMenu" => press(emu, None),
            "LinkTrade_TradeSummaryMenu.b_button" => {
                ensure!(
                    matches!(self.plan, Plan::Withdraw(_)),
                    "unexpected withdrawal"
                );
                self.returning = true;
                press(emu, None);
            }
            "LinkTrade_TradeSummaryMenu.try_trade" => press(emu, None),
            "LinkTrade_TradeSummaryMenu.cancel_trade" => {
                self.view.refused = true;
                self.console
                    .trace
                    .display_checkpoint(&self.console.emu, "trade-refused.png");
            }
            "LinkTradePartymonMenuCheckCancel" => {
                ensure!(
                    matches!(self.plan, Plan::Finish | Plan::RequestExit),
                    "unexpected exit from party selection"
                );
                // A single quit returns to the Cancel row. Down selects the first party slot.
                press(
                    emu,
                    Some(if self.returning {
                        Button::Down
                    } else {
                        Button::A
                    }),
                );
            }
            "DoMenuJoypadLoop" => {
                let x = emu.byte("w2DMenuCursorInitX")?;
                let y = emu.byte("w2DMenuCursorInitY")?;
                let button = match (x, y, self.plan) {
                    (1, 16, Plan::Withdraw(_)) => Button::B,
                    (1, 16, Plan::Summary { .. }) => Button::A,
                    (1, 16, _) => Button::Right,
                    (11, 16, _) => Button::A,
                    (11, 8, Plan::Offer(_, decision)) => {
                        trace.display_checkpoint(emu, "trade-prompt.png");
                        match decision {
                            TradeDecision::Accept => Button::A,
                            TradeDecision::Cancel => Button::Down,
                            TradeDecision::Back => Button::B,
                        }
                    }
                    _ => bail!("unexpected trade menu at ({x}, {y})"),
                };
                // Let the game see the release of A before the next press.
                press(&mut self.console.emu, None);
                self.menu = Some(button);
            }
            "Do2DMenuRTCJoypad" => {
                if let Some(button) = self.menu.take() {
                    press(emu, Some(button));
                }
                if matches!(self.plan, Plan::Offer(_, TradeDecision::Cancel))
                    && emu.byte("w2DMenuCursorInitY")? == 8
                    && emu.byte("wMenuCursorY")? == 2
                {
                    press(emu, Some(Button::A));
                }
            }
            "LinkTrade.canceled" | "LinkTrade.try_trade" => press(emu, None),
            "LinkTrade.finish_cancel" => {
                message(self.console)?;
                self.console
                    .trace
                    .display_checkpoint(&self.console.emu, "trade-canceled.png");
            }
            "LinkTrade.do_trade" => press(emu, Some(Button::A)),
            "PlaceWaitingTextAndSyncAndExchangeNybble"
            | "Serial_PlaceWaitingTextAndSyncAndExchangeNybble" => {
                if self.view.refused {
                    message(self.console)?;
                }
                ensure!(
                    self.points.len() == POINTS.len() + 1,
                    "nested trade exchange"
                );
                self.points.push(self.console.emu.caller()?);
            }
            "SaveAfterLinkTrade" => self.saving = true,
            "Gen2ToGen2LinkComms" if self.saving => {
                self.view.saved = true;
                trace.checkpoint(emu, "trade-completed.png");
                press(emu, None);
                message(self.console)?;
            }
            "Gen2ToGen2LinkComms" => {}
            "PlaceWholeStringInBoxAtOnce" => self.text = Some(TextBox::begin(emu)?),
            "ExitLinkCommunications" => {
                ensure!(
                    matches!(self.plan, Plan::Finish),
                    "trade connection closed early"
                );
                self.done = true;
            }
            "SerialDisconnected" => bail!("game detected a disconnected trade cable"),
            "Crash" => bail!(
                "game crash in link trade, code {}",
                emu.gb.inspect().cpu().a
            ),
            _ => unreachable!(),
        }
        Ok(())
    }

    fn finish(mut self) -> Result<TradeView> {
        ensure!(
            self.points.len() == POINTS.len() + 1,
            "incomplete trade exchange"
        );
        let trace = &mut self.console.trace;
        self.view.messages = trace.messages.clone();
        writeln!(
            trace.log,
            "Trade result: refused={}, saved={}",
            self.view.refused, self.view.saved
        )?;
        Ok(self.view)
    }
}

impl Endpoint for Runner<'_> {
    fn console(&mut self) -> &mut Console {
        self.console
    }

    fn elapsed(&self) -> u64 {
        self.console.emu.gb.elapsed_dots() - self.start
    }

    fn done(&self) -> bool {
        self.done
    }

    fn advance(&mut self, budget: u64) -> Result<()> {
        let Some(hit) = cable::next(self.console, &self.points, &mut self.text, budget)? else {
            return Ok(());
        };
        ensure!(hit != RETURN, "trade routine returned unexpectedly");
        if self.points.len() > POINTS.len() + 1 && self.points.last() == Some(&hit) {
            self.points.pop();
            return self.exchange();
        }
        let name = POINTS
            .iter()
            .zip(&self.points)
            .find_map(|(&name, &p)| (p == hit).then_some(name))
            .context("unknown trade breakpoint")?;
        self.action(name)?;
        if !self.done {
            self.console.emu.gb.step();
        }
        Ok(())
    }
}

pub(super) fn run(
    [clock, peer]: &mut [Console; 2],
    [a, b]: [Plan; 2],
    frames: u32,
    bytes: &mut Vec<LinkByte>,
) -> Result<[TradeView; 2]> {
    let cable = Cable::connect(&mut clock.emu, &mut peer.emu);
    let mut first = Runner::new(clock, a)?;
    let mut second = Runner::new(peer, b)?;
    cable::run(cable, &mut first, &mut second, frames, bytes, "link trade")?;
    Ok([first.finish()?, second.finish()?])
}
