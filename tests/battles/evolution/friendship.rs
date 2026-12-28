//! The level gain adds two points of friendship at this threshold.
use super::*;
use TimeOfDay::*;

fn threshold(timing: Evolution, species: Species, end: u8, expected: Species) -> Result<()> {
    let user = candidate(species).happiness(end - 2);
    let b = level_gain(trainer(user, timing), timing)?;
    assert_eq!(b.happiness(Player, 1)?, end);
    check_species(&b, timing, expected)
}

both_timings!(azurill_at_159, threshold(AZURILL, 159, AZURILL));
both_timings!(azurill_at_160, threshold(AZURILL, 160, MARILL));

both_timings!(chansey_at_159, threshold(CHANSEY, 159, CHANSEY));
both_timings!(chansey_at_160, threshold(CHANSEY, 160, BLISSEY));

both_timings!(cleffa_at_159, threshold(CLEFFA, 159, CLEFFA));
both_timings!(cleffa_at_160, threshold(CLEFFA, 160, CLEFAIRY));

both_timings!(golbat_at_159, threshold(GOLBAT, 159, GOLBAT));
both_timings!(golbat_at_160, threshold(GOLBAT, 160, CROBAT));

both_timings!(igglybuff_at_159, threshold(IGGLYBUFF, 159, IGGLYBUFF));
both_timings!(igglybuff_at_160, threshold(IGGLYBUFF, 160, JIGGLYPUFF));

both_timings!(munchlax_at_159, threshold(MUNCHLAX, 159, MUNCHLAX));
both_timings!(munchlax_at_160, threshold(MUNCHLAX, 160, SNORLAX));

both_timings!(pichu_at_159, threshold(PICHU, 159, PICHU));
both_timings!(pichu_at_160, threshold(PICHU, 160, PIKACHU));

both_timings!(togepi_at_159, threshold(TOGEPI, 159, TOGEPI));
both_timings!(togepi_at_160, threshold(TOGEPI, 160, TOGETIC));

fn eevee(timing: Evolution, time: TimeOfDay, end: u8, expected: Species) -> Result<()> {
    let lead = candidate(EEVEE).happiness(end - 2);
    let b = level_gain(trainer(lead, timing).time_of_day(time), timing)?;
    assert_eq!(b.happiness(Player, 1)?, end);
    check_species(&b, timing, expected)
}

both_timings!(eevee_at_159_morning, eevee(Morning, 159, EEVEE));
both_timings!(eevee_at_160_morning, eevee(Morning, 160, ESPEON));

both_timings!(eevee_at_159_day, eevee(Day, 159, EEVEE));
both_timings!(eevee_at_160_day, eevee(Day, 160, ESPEON));

both_timings!(eevee_at_159_evening, eevee(Evening, 159, EEVEE));
both_timings!(eevee_at_160_evening, eevee(Evening, 160, UMBREON));

both_timings!(eevee_at_159_night, eevee(Night, 159, EEVEE));
both_timings!(eevee_at_160_night, eevee(Night, 160, UMBREON));

fn pichu(timing: Evolution, form: u8, expected: Species) -> Result<()> {
    let user = candidate(PICHU).form(form).happiness(200);
    let b = level_gain(trainer(user, timing), timing)?;
    check_species(&b, timing, expected)
}

both_timings!(a_plain_pichu_can_evolve, pichu(form::PLAIN, PIKACHU));
both_timings!(
    a_spiky_eared_pichu_cannot_evolve,
    pichu(form::SPIKY_EARED, PICHU)
);
