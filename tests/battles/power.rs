mod hidden_power;
mod low_kick;
mod magnitude;
mod reversal;

// Neutral physical damage before a type, item, ability or other modifier.
// The tests supply the power independently of the game's move table.
fn physical(t: &pc_test_suite::Turn, side: pc_test_suite::Side, power: u32) -> u32 {
    let user = t.before.active(side);
    let target = t.before.active(side.other());
    let factor = 2 * u32::from(user.level) / 5 + 2;
    factor * power * u32::from(user.attack) / u32::from(target.defense) / 50 + 2
}
