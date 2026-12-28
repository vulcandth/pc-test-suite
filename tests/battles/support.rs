use pc_test_suite::prelude::*;
use std::cmp::Ordering;

/// Compare two battles. Only the ability on one side changes.
pub(super) struct Damage {
    attacker: Mon,
    target: Mon,
    attack: Move,
    setup: Option<(Move, Move)>,
    critical: bool,
    first: Option<Side>,
}

impl Damage {
    pub(super) fn new(attacker: Mon, target: Mon, attack: Move) -> Self {
        Self {
            attacker,
            target,
            attack,
            setup: None,
            critical: false,
            first: None,
        }
    }

    pub(super) fn after(mut self, player: Move, opponent: Move) -> Self {
        self.setup = Some((player, opponent));
        self
    }

    pub(super) fn critical(mut self) -> Self {
        self.critical = true;
        self
    }

    pub(super) fn first(mut self, side: Side) -> Self {
        self.first = Some(side);
        self
    }

    fn sample(&self, side: Side, ability: Ability) -> Result<(Battle, u16)> {
        let mut attacker = self.attacker.clone();
        let mut target = self.target.clone();
        match side {
            Player => attacker = attacker.ability(ability),
            Opponent => target = target.ability(ability),
        }
        let mut b = Battle::new(attacker, target)?;
        if let Some((p, o)) = self.setup {
            b.turn(p, o)?;
        }
        let t = b
            .roll_in(24, if self.critical { 0 } else { 23 })
            .roll_in(16, 15)
            .turn(self.attack, SPLASH)?;
        if let Some(first) = self.first {
            assert_eq!(t.first, first);
        }
        assert_eq!(t.messages.has("A critical hit!"), self.critical);
        let hp = t.before_residual.opponent.hp;
        assert!(
            hp > 0,
            "A knockout can limit the damage from {:?}",
            self.attack
        );
        assert!(hp < t.before.opponent.hp, "{:?} must hit", self.attack);
        Ok((b, t.before.opponent.hp - hp))
    }

    pub(super) fn compare(
        &self,
        side: Side,
        subject: Ability,
        control: Ability,
        expected: Ordering,
    ) -> Result<()> {
        let (_test_battle, actual) = self.sample(side, subject)?;
        let (_control_battle, baseline) = self.sample(side, control)?;
        assert_eq!(
            actual.cmp(&baseline),
            expected,
            "{:?} damage with {subject:?} = {actual}, with {control:?} = {baseline}",
            self.attack
        );
        Ok(())
    }
}
