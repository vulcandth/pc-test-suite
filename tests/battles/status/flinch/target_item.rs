use super::*;
use crate::support::sides::both_sides;
use item::{EVIOLITE, SHELL_BELL};

// The target's item must not change the chance of a flinch.
// Eviolite changes Defense. Each attack must still hit the target.

both_sides!(
    kings_rock_works_against_shell_bell_on_9,
    cloak(KingsRock, SHELL_BELL, 9, true),
    ignore_both = "The target's item changes the chance of a flinch. See docs/regressions.md."
);

both_sides!(
    kings_rock_fails_against_shell_bell_on_10,
    cloak(KingsRock, SHELL_BELL, 10, false)
);

both_sides!(
    kings_rock_works_against_eviolite_on_9,
    cloak(KingsRock, EVIOLITE, 9, true)
);

both_sides!(
    kings_rock_fails_against_eviolite_on_10,
    cloak(KingsRock, EVIOLITE, 10, false),
    ignore_both = "The target's item changes the chance of a flinch. See docs/regressions.md."
);

both_sides!(
    razor_fang_works_against_shell_bell_on_9,
    cloak(RazorFang, SHELL_BELL, 9, true),
    ignore_both = "The target's item changes the chance of a flinch. See docs/regressions.md."
);

both_sides!(
    razor_fang_fails_against_shell_bell_on_10,
    cloak(RazorFang, SHELL_BELL, 10, false)
);

both_sides!(
    razor_fang_works_against_eviolite_on_9,
    cloak(RazorFang, EVIOLITE, 9, true)
);

both_sides!(
    razor_fang_fails_against_eviolite_on_10,
    cloak(RazorFang, EVIOLITE, 10, false),
    ignore_both = "The target's item changes the chance of a flinch. See docs/regressions.md."
);

both_sides!(
    stench_works_against_shell_bell_on_9,
    cloak(Stench, SHELL_BELL, 9, true),
    ignore_both = "The target's item changes the chance of a flinch. See docs/regressions.md."
);

both_sides!(
    stench_fails_against_shell_bell_on_10,
    cloak(Stench, SHELL_BELL, 10, false)
);

both_sides!(
    stench_works_against_eviolite_on_9,
    cloak(Stench, EVIOLITE, 9, true)
);

both_sides!(
    stench_fails_against_eviolite_on_10,
    cloak(Stench, EVIOLITE, 10, false),
    ignore_both = "The target's item changes the chance of a flinch. See docs/regressions.md."
);

both_sides!(
    serene_grace_and_kings_rock_works_against_shell_bell_on_19,
    cloak(GraceRock, SHELL_BELL, 19, true),
    ignore_both = "The target's item changes the chance of a flinch. See docs/regressions.md."
);

both_sides!(
    serene_grace_and_kings_rock_fails_against_shell_bell_on_20,
    cloak(GraceRock, SHELL_BELL, 20, false)
);

both_sides!(
    serene_grace_and_kings_rock_works_against_eviolite_on_19,
    cloak(GraceRock, EVIOLITE, 19, true)
);

both_sides!(
    serene_grace_and_kings_rock_fails_against_eviolite_on_20,
    cloak(GraceRock, EVIOLITE, 20, false),
    ignore_both = "The target's item changes the chance of a flinch. See docs/regressions.md."
);

both_sides!(
    headbutt_works_against_shell_bell_on_29,
    cloak(Headbutt, SHELL_BELL, 29, true)
);

both_sides!(
    headbutt_fails_against_shell_bell_on_30,
    cloak(Headbutt, SHELL_BELL, 30, false)
);

both_sides!(
    headbutt_works_against_eviolite_on_29,
    cloak(Headbutt, EVIOLITE, 29, true)
);

both_sides!(
    headbutt_fails_against_eviolite_on_30,
    cloak(Headbutt, EVIOLITE, 30, false)
);
