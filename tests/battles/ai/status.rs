use super::*;

// Offer the status move first. The game must reject that roll if the move has no effect.
fn status(target: Mon, movement: Move, expected: Move) -> Result<()> {
    let mut b = Battle::new(target, mon(EEVEE, [movement, TACKLE]))?;
    b.ai_move_rolls([0]);
    decision(&mut b, expected)
}

#[test]
fn avoids_thunder_wave_against_electric() -> Result<()> {
    status(
        mon(PIKACHU, [SPLASH]).ability(ability::STATIC),
        THUNDER_WAVE,
        TACKLE,
    )
}

#[test]
fn can_paralyze_a_normal_type() -> Result<()> {
    status(mon(EEVEE, [SPLASH]), THUNDER_WAVE, THUNDER_WAVE)
}

#[test]
fn avoids_a_burn_against_fire() -> Result<()> {
    status(mon(CHARMANDER, [SPLASH]), WILL_O_WISP, TACKLE)
}

#[test]
fn can_burn_a_water_type() -> Result<()> {
    status(mon(SQUIRTLE, [SPLASH]), WILL_O_WISP, WILL_O_WISP)
}

#[test]
fn avoids_toxic_against_poison() -> Result<()> {
    status(mon(KOFFING, [SPLASH]), TOXIC, TACKLE)
}

#[test]
fn can_poison_a_normal_type() -> Result<()> {
    status(mon(EEVEE, [SPLASH]), TOXIC, TOXIC)
}

#[test]
fn avoids_a_second_status() -> Result<()> {
    status(player().status(Status::Burn), TOXIC, TACKLE)
}

#[test]
fn can_poison_a_healthy_target() -> Result<()> {
    status(player(), TOXIC, TOXIC)
}

#[test]
fn avoids_hypnosis_against_insomnia() -> Result<()> {
    status(
        mon(HOOTHOOT, [SPLASH]).ability(ability::INSOMNIA),
        HYPNOSIS,
        TACKLE,
    )
}

#[test]
fn can_use_hypnosis_without_insomnia() -> Result<()> {
    status(
        mon(HOOTHOOT, [SPLASH]).ability(ability::KEEN_EYE),
        HYPNOSIS,
        HYPNOSIS,
    )
}
