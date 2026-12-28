pub(crate) mod attacks;
pub(crate) mod bag;
pub(crate) mod capture;
pub(crate) mod items;
pub(crate) mod moves;
pub(crate) mod pockets;
pub(crate) mod sides;

use pc_test_suite::prelude::*;
use std::cmp::Ordering;

/// Only one item, ability, or status changes between the two battles.
pub(super) trait DamageCondition: Copy + std::fmt::Debug {
    fn apply(self, member: Mon) -> Mon;
}

impl DamageCondition for Ability {
    fn apply(self, member: Mon) -> Mon {
        member.ability(self)
    }
}

impl DamageCondition for pc_test_suite::Item {
    fn apply(self, member: Mon) -> Mon {
        member.item(self)
    }
}

impl DamageCondition for Status {
    fn apply(self, member: Mon) -> Mon {
        member.status(self)
    }
}

pub(super) struct Damage {
    attacker: Mon,
    target: Mon,
    attack: Move,
    response: Move,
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
            response: SPLASH,
            setup: None,
            critical: false,
            first: None,
        }
    }

    pub(super) fn after(mut self, player: Move, opponent: Move) -> Self {
        self.setup = Some((player, opponent));
        self
    }

    pub(super) fn response(mut self, action: Move) -> Self {
        self.response = action;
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

    fn sample(&self, side: Side, condition: impl DamageCondition) -> Result<(Battle, u16)> {
        let mut attacker = self.attacker.clone();
        let mut target = self.target.clone();
        match side {
            Player => attacker = condition.apply(attacker),
            Opponent => target = condition.apply(target),
        }
        let mut b = Battle::new(attacker, target)?;
        if let Some((p, o)) = self.setup {
            b.turn(p, o)?;
        }
        let t = b
            .roll_in(24, if self.critical { 0 } else { 23 })
            .roll_in(16, 15)
            .turn(self.attack, self.response)?;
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

    pub(super) fn compare<T: DamageCondition>(
        &self,
        side: Side,
        subject: T,
        control: T,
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

/// The slower attacker has No Guard. The target has already acted.
/// The selected roll applies to the secondary effect.
pub(crate) fn effect_roll(attack: Move, roll: u8) -> Result<Battle> {
    let mut b = Battle::new(
        mon(MACHOP, [attack]).ability(ability::NO_GUARD),
        mon(MEW, [SPLASH]).ability(ability::MAGIC_GUARD),
    )?;
    let t = b.roll_in(24, 23).roll_in(100, roll).turn(attack, SPLASH)?;
    assert_eq!(t.first, Opponent);
    assert!(b.opponent().hp > 0 && b.opponent().hp < b.opponent().max_hp);
    Ok(b)
}

/// A flinch can prevent an action only before the target acts.
pub(crate) fn flinch_roll(attack: Move, roll: u8) -> Result<Battle> {
    let mut b = Battle::new(
        mon(RAICHU, [attack]).ability(ability::NO_GUARD),
        mon(MEW, [SWORDS_DANCE]).ability(ability::MAGIC_GUARD),
    )?;
    let t = b
        .roll_in(24, 23)
        .roll_in(100, roll)
        .turn(attack, SWORDS_DANCE)?;
    assert_eq!(t.first, Player);
    assert!(b.opponent().hp > 0 && b.opponent().hp < b.opponent().max_hp);
    Ok(b)
}

/// Shield Dust prevents a secondary effect on the target.
pub(crate) fn hit_caterpie(attack: Move, ability: Ability) -> Result<Battle> {
    let mut b = Battle::new(
        mon(MACHOP, [attack]).ability(ability::NO_GUARD),
        mon(CATERPIE, [SPLASH]).ability(ability),
    )?;
    b.roll_in(24, 23).turn(attack, SPLASH)?;
    assert!(b.opponent().hp > 0 && b.opponent().hp < b.opponent().max_hp);
    Ok(b)
}
