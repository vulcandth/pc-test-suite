//! Safari encounters have one action per turn. The player sends no party member.
use super::{Battle, BattleBuilder};
use crate::{
    Emulator, Member, Messages, Outcome, capture,
    emulator::{FRAME, RETURN},
    setup::Encounter,
};
use anyhow::{Context, Result, bail, ensure};

/// The game has a separate menu and turn loop in the Safari Zone.
pub type SafariBattle = Battle<SafariState>;

/// The numbers are the cursor positions on the Safari menu.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SafariAction {
    Ball = 1,
    Bait = 2,
    Rock = 3,
    Run = 4,
}

/// The game checks the timers before the escape roll.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SafariState {
    pub opponent: Member,
    pub balls: u8,
    pub eating: u8,
    pub anger: u8,
    /// This value does not include the Safari Ball or the HP adjustment.
    pub base_rate: u8,
    pub outcome: Outcome,
}

impl SafariState {
    fn read(emu: &Emulator, outcome: Outcome) -> Result<Self> {
        Ok(Self {
            opponent: Member::read(emu, "wEnemyMon")?,
            balls: emu.byte("wSafariBallsRemaining")?,
            eating: emu.byte("wSafariMonEating")?,
            anger: emu.byte("wSafariMonAngerCount")?,
            base_rate: emu.byte("wEnemyMonCatchRate")?,
            outcome,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SafariTurn {
    pub number: u32,
    pub before: SafariState,
    pub after: SafariState,
    pub messages: Messages,
    pub catch_rate: Option<u8>,
    pub capture: Option<crate::Capture>,
}

impl BattleBuilder {
    /// Start a Safari Zone encounter. Specify the number of Safari Balls that remain.
    pub fn safari(mut self, balls: u8) -> Result<SafariBattle> {
        ensure!(
            (1..=30).contains(&balls),
            "a Safari encounter requires 1 to 30 Safari Balls"
        );
        self.encounter = Encounter::Safari(balls);
        self.start_with(|emu| SafariState::read(emu, Outcome::InProgress))
    }
}

impl SafariBattle {
    /// Select a menu action. Use `rolls` for the duration and the escape check.
    pub fn turn(&mut self, action: SafariAction) -> Result<SafariTurn> {
        ensure!(!self.failed, "cannot continue a failed battle");
        ensure!(
            self.state.outcome == Outcome::InProgress,
            "the Safari battle ended"
        );
        self.number += 1;
        self.trace.start_turn(&self.emu, self.number);
        self.trace.log.push_str(&format!(
            "Safari turn {}: {action:?} {:?}\n",
            self.number, self.choices
        ));
        match self.execute(action) {
            Ok(t) => {
                self.state = t.after;
                self.trace.log.push_str(&format!("After: {:?}\n", t.after));
                Ok(t)
            }
            Err(err) => {
                self.failed = true;
                let note = crate::artifacts::capture(
                    &self.emu,
                    &self.root,
                    &self.trace,
                    &format!("{err:#}"),
                );
                Err(err.context(format!("Safari turn {} ({action:?}): {note}", self.number)))
            }
        }
    }

    /// Complete the encounter. The last turn keeps its original snapshots.
    pub fn finish(&mut self) -> Result<()> {
        self.finish_as(self.state.outcome)
    }

    fn execute(&mut self, action: SafariAction) -> Result<SafariTurn> {
        let emu = &mut self.emu;
        let trace = &mut self.trace;
        self.choices.check_ranges()?;
        let hooks = [
            "SafariBattleTurn",
            "BattleMenu.loop",
            "BattleRandom",
            "BattleMenu_SafariBall.run",
            "Crash",
        ];
        let labels = hooks.iter().chain(capture::HOOKS).copied();
        let mut points = labels
            .clone()
            .map(|label| emu.breakpoint(label))
            .collect::<Result<Vec<_>>>()?;
        points.push(RETURN);
        let deadline = emu.gb.elapsed_dots() + FRAME * u64::from(self.frame_budget);
        let mut ball = capture::Throw::default();
        let mut caught = false;
        let mut selected = false;
        emu.gb.step();
        let outcome = loop {
            let hit = crate::messages::until(emu, &points, deadline, trace)?;
            if hit == RETURN {
                if caught {
                    break Outcome::Caught;
                }
                ensure!(
                    emu.byte("wBattleResult")? & 0xf == 2,
                    "unexpected Safari battle result"
                );
                break if action == SafariAction::Run {
                    Outcome::Escaped
                } else {
                    Outcome::Fled
                };
            }
            let label = labels
                .clone()
                .zip(&points)
                .find_map(|(label, &point)| (point == hit).then_some(label))
                .context("unexpected Safari breakpoint")?;
            match label {
                "SafariBattleTurn" => break Outcome::InProgress,
                "BattleMenu.loop" => {
                    ensure!(!selected, "Safari menu opened twice");
                    selected = true;
                    emu.set("wBattleMenuCursorBuffer", action as u8)?;
                    emu.jump("BattleMenu.next")?;
                }
                "BattleRandom" => self.choices.handle_roll(emu, None, trace)?,
                "BattleMenu_SafariBall.run" => {
                    caught = true;
                    emu.gb.step();
                }
                "Crash" => bail!("game crash, code {}", emu.gb.inspect().cpu().a),
                _ => ball.handle(label, emu, &mut self.choices, deadline, trace)?,
            }
        };
        ensure!(selected, "the game skipped the Safari menu");
        self.choices.check_used()?;
        Ok(SafariTurn {
            number: self.number,
            before: self.state,
            after: SafariState::read(emu, outcome)?,
            messages: trace.messages.clone(),
            catch_rate: ball.rate,
            capture: ball.capture,
        })
    }
}
