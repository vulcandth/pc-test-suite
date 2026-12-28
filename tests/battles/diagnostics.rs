use pc_test_suite::prelude::*;
use std::{
    fs,
    io::BufReader,
    panic,
    path::{Path, PathBuf},
    time::SystemTime,
};

mod evolution_choice;
mod link;
mod openings;
mod waits;

fn scratch() -> PathBuf {
    let stamp = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("target/diagnostics/{stamp}"))
}

fn read_image(path: &Path) -> Result<Vec<[u8; 3]>> {
    let file = BufReader::new(fs::File::open(path)?);
    let mut reader = png::Decoder::new(file).read_info()?;
    let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
    let image = reader.next_frame(&mut pixels)?;
    assert_eq!((image.width, image.height), (160, 144));
    let (rgb, _) = pixels.as_chunks::<3>();
    assert!(
        rgb.iter().any(|pixel| pixel != &rgb[0]),
        "blank screenshot at {}",
        path.display()
    );
    Ok(rgb.to_vec())
}

fn check_image(path: &Path) -> Result<()> {
    read_image(path).map(drop)
}

fn check_question(path: &Path) -> Result<Vec<[u8; 3]>> {
    let rgb = read_image(path)?;
    // Exclude the border, the party sprites, and the menu from the text check.
    let text = (108..132).any(|y| {
        let start = y * 160 + 8;
        rgb[start..start + 144].iter().any(|p| p != &rgb[start])
    });
    assert!(text, "empty question area in {}", path.display());
    // Keep only the cursor column of the Yes/No menu.
    Ok((64..88)
        .flat_map(|y| rgb[160 * y + 120..160 * y + 128].iter().copied())
        .collect())
}

fn failed_probe(
    expected: &str,
    test: impl FnOnce(&Path) -> Result<()> + panic::UnwindSafe,
) -> Result<PathBuf> {
    let mut dirs = failed_probes(expected, test)?;
    assert_eq!(dirs.len(), 1, "expected one failure report");
    Ok(dirs.pop().unwrap())
}

fn failed_probes(
    expected: &str,
    test: impl FnOnce(&Path) -> Result<()> + panic::UnwindSafe,
) -> Result<Vec<PathBuf>> {
    let root = scratch();
    match panic::catch_unwind(|| test(&root)) {
        Ok(result) => {
            result?;
            panic!("expected a failure with {expected:?}");
        }
        Err(payload) => {
            let message = payload
                .downcast_ref::<String>()
                .map(String::as_str)
                .or_else(|| payload.downcast_ref::<&str>().copied());
            if !message.is_some_and(|m| m.contains(expected)) {
                panic::resume_unwind(payload);
            }
        }
    }
    reports(&root)
}

fn reports(root: &Path) -> Result<Vec<PathBuf>> {
    fs::read_dir(root)?.map(|entry| Ok(entry?.path())).collect()
}

#[test]
fn failed_assertion_captures_a_rendered_lcd_frame() -> Result<()> {
    let dir = failed_probe("diagnostic probe", |root| {
        let mut b = Battle::builder(mon(EEVEE, [GROWL]), mon(MAGIKARP, [SPLASH]))
            .artifacts(root)
            .start()?;
        b.turn(GROWL, SPLASH)?;
        // Deliberate test failure, caught here to exercise normal assertion unwinding.
        assert_eq!(b.opponent().stage(Attack), 99, "diagnostic probe");
        Ok(())
    })?;
    for name in ["before.png", "after-first.png", "before-residual.png"] {
        assert!(dir.join(name).is_file(), "missing {name}");
    }
    for name in ["failure.png", "settled.png", "message-01.png"] {
        check_image(&dir.join(name))?;
    }
    let log = fs::read_to_string(dir.join("trace.txt"))?;
    assert!(log.contains("Turn 1: Move(GROWL) vs Move(SPLASH)"));
    let failure = fs::read_to_string(dir.join("failure.txt"))?;
    for line in [
        "diagnostics.rs:",
        "diagnostic probe",
        "left: -1",
        "right: 99",
        "Turn 1: Move(GROWL) vs Move(SPLASH)",
        "Eevee used Growl!",
    ] {
        assert!(failure.contains(line), "missing {line:?} in {failure}");
        assert!(log.contains(line), "missing {line:?} in the trace");
    }
    let frame = |prefix: &str| -> u64 {
        let value = log
            .lines()
            .find_map(|line| line.strip_prefix(prefix))
            .unwrap();
        value.split(':').next().unwrap().parse().unwrap()
    };
    assert_eq!(
        frame("Display copy at frame "),
        frame("Failure LCD frame: ") + 4
    );
    Ok(())
}

#[test]
fn crash_image_shows_the_error_screen_without_a_change_to_the_cpu() -> Result<()> {
    let dir = scratch();
    fs::create_dir_all(&dir)?;
    let b = Battle::new(mon(EEVEE, [SPLASH]), mon(SNORLAX, [SPLASH]))?;
    let mut e = b.emulator().fork()?;
    let crash = e.call("CrashRst38").unwrap_err();
    assert!(crash.to_string().contains("game crash (code 1)"));
    let stopped = e.location();
    let before = dir.join("before.png");
    let after = dir.join("after.png");
    e.screenshot(&before)?;
    e.settled_screenshot(&after)?;
    assert_eq!(e.location(), stopped);
    check_image(&after)?;
    assert_ne!(fs::read(before)?, fs::read(after)?);
    Ok(())
}

#[test]
fn failed_message_assertion_exports_the_whole_battle() -> Result<()> {
    let dir = failed_probe("missing message", |root| {
        let mut b = Battle::builder(mon(EEVEE, [GROWL, TACKLE]), mon(MAGIKARP, [SPLASH]))
            .artifacts(root)
            .start()?;
        b.turn(GROWL, SPLASH)?;
        b.turn(TACKLE, SPLASH)?;
        b.messages().assert_has("Eevee used Growl!");
        Ok(())
    })?;
    let text = fs::read_to_string(dir.join("messages.txt"))?;
    let (first, second) = text.split_once("Turn 2\n").unwrap();
    assert!(first.contains("Go! Eevee!"));
    assert!(first.contains("Eevee used Growl!"));
    assert!(second.contains("Eevee used Tackle!"));
    let log = fs::read_to_string(dir.join("trace.txt"))?;
    assert!(log.contains("Eevee used Growl!"));
    assert!(log.contains("Eevee used Tackle!"));
    let failure = fs::read_to_string(dir.join("failure.txt"))?;
    assert!(failure.contains("missing message"));
    assert!(failure.contains("Turn 2: Move(TACKLE) vs Move(SPLASH)"));
    assert!(failure.contains("Eevee used Tackle!"));
    Ok(())
}

#[test]
fn failure_after_victory_keeps_the_evolution_image() -> Result<()> {
    let dir = failed_probe("missing message", |root| {
        let target = mon(MAGIKARP, [SPLASH]).level(5).hp(1);
        let mut b = Battle::builder(
            mon(ONIX, [QUICK_ATTACK])
                .item(item::METAL_COAT)
                .level(30)
                .xp_to_next(1),
            [target.clone(), target],
        )
        .evolution(Evolution::DuringBattle)
        .artifacts(root)
        .start()?;
        b.turn(QUICK_ATTACK, SPLASH)?;
        b.turn(QUICK_ATTACK, SPLASH)?;
        b.finish()?;
        b.messages().assert_has("not a victory message");
        Ok(())
    })?;
    check_image(&dir.join("evolution.png"))?;
    let log = fs::read_to_string(dir.join("trace.txt"))?;
    assert!(log.contains("evolved into Steelix!"));
    assert!(log.contains("Player slot 1: party"));
    let text = fs::read_to_string(dir.join("messages.txt"))?;
    assert!(text.contains("Finish\n"));
    Ok(())
}

#[test]
fn a_roll_at_the_upper_limit_fails() -> Result<()> {
    let mut b = Battle::builder(mon(EEVEE, [TACKLE]), mon(SNORLAX, [SPLASH]))
        .artifacts(scratch())
        .start()?;
    let err = b.roll_in(16, 16).turn(TACKLE, SPLASH).unwrap_err();
    assert!(format!("{err:#}").contains("outside 0..16"));
    Ok(())
}

#[test]
fn an_unused_range_fails_the_turn() -> Result<()> {
    let mut b = Battle::builder(mon(EEVEE, [SPLASH]), mon(SNORLAX, [SPLASH]))
        .artifacts(scratch())
        .start()?;
    let err = b.roll_in(16, 0).turn(SPLASH, SPLASH).unwrap_err();
    assert!(format!("{err:#}").contains("unused BattleRandomRange"));
    Ok(())
}

#[test]
fn a_missing_choice_for_conversion_reports_the_menu() -> Result<()> {
    let mut b = Battle::builder(
        mon(PORYGON, [CONVERSION, WATER_GUN]),
        mon(SNORLAX, [SPLASH]),
    )
    .artifacts(scratch())
    .start()?;
    let err = b.turn(CONVERSION, SPLASH).unwrap_err();
    assert!(format!("{err:#}").contains("choose_move"), "{err:#}");
    Ok(())
}

#[test]
fn an_unused_move_selection_fails_the_turn() -> Result<()> {
    let mut b = Battle::builder(mon(EEVEE, [SPLASH]), mon(SNORLAX, [SPLASH]))
        .artifacts(scratch())
        .start()?;
    let err = b.choose_move(SPLASH).turn(SPLASH, SPLASH).unwrap_err();
    assert!(format!("{err:#}").contains("unused move menu"));
    Ok(())
}

#[test]
fn timeout_is_bounded_and_reports_its_location() -> Result<()> {
    let mut b = Battle::builder(mon(EEVEE, [TACKLE]), mon(MAGIKARP, [SPLASH]))
        .artifacts(scratch())
        .frame_budget(1)
        .start()?;
    let err = b.turn(TACKLE, SPLASH).unwrap_err();
    assert!(format!("{err:#}").contains("timed out at"));
    Ok(())
}

#[test]
fn move_not_in_the_team_fails_before_resolution() -> Result<()> {
    let mut b = Battle::builder(mon(EEVEE, [TACKLE]), mon(MAGIKARP, [SPLASH]))
        .artifacts(scratch())
        .start()?;
    let err = b.turn(THUNDERBOLT, SPLASH).unwrap_err();
    assert!(format!("{err:#}").contains("does not know THUNDERBOLT"));
    assert_eq!(b.emulator().byte("wTotalBattleTurns")?, 0);
    Ok(())
}

#[test]
fn zero_pp_rejects_a_selected_move() -> Result<()> {
    let user = mon(EEVEE, [TACKLE, SPLASH]).pp(TACKLE, 0);
    let mut b = Battle::builder(user, mon(MAGIKARP, [SPLASH]))
        .artifacts(scratch())
        .start()?;
    let err = b.turn(TACKLE, SPLASH).unwrap_err();
    assert!(format!("{err:#}").contains("no PP left"));
    Ok(())
}

#[test]
fn choice_lock_rejects_changing_moves() -> Result<()> {
    let user = mon(EEVEE, [TACKLE, SPLASH]).item(item::CHOICE_BAND);
    let mut b = Battle::builder(user, mon(SNORLAX, [SPLASH]))
        .artifacts(scratch())
        .start()?;
    b.turn(TACKLE, SPLASH)?;
    let err = b.turn(SPLASH, SPLASH).unwrap_err();
    assert!(format!("{err:#}").contains("Choice item lock"));
    Ok(())
}

#[test]
fn trapped_opponent_cannot_switch() -> Result<()> {
    let team = [mon(SQUIRTLE, [SPLASH]), mon(MAGIKARP, [SPLASH])];
    let mut b = Battle::builder(mon(GASTLY, [MEAN_LOOK, SPLASH]), team)
        .artifacts(scratch())
        .start()?;
    b.turn(MEAN_LOOK, SPLASH)?;
    let err = b.turn(SPLASH, switch(2)).unwrap_err();
    assert!(format!("{err:#}").contains("Opponent is trapped"));
    Ok(())
}

#[test]
fn an_invalid_action_exports_the_reason_without_a_panic() -> Result<()> {
    let root = scratch();
    let mut b = Battle::builder(mon(EEVEE, [SPLASH]), mon(MAGIKARP, [SPLASH]))
        .artifacts(&root)
        .start()?;
    assert!(b.turn(GROWL, SPLASH).is_err());
    let dir = fs::read_dir(&root)?
        .next()
        .expect("missing failure")?
        .path();
    let message = fs::read_to_string(dir.join("failure.txt"))?;
    assert!(message.contains("does not know GROWL"), "{message}");
    assert!(message.contains("Turn 1: Move(GROWL)"));
    Ok(())
}

#[test]
fn concurrent_failures_keep_separate_assertion_text() -> Result<()> {
    fn report(marker: &'static str) -> Result<String> {
        let path = failed_probe(marker, |root| {
            let _b = Battle::builder(mon(EEVEE, [SPLASH]), mon(MAGIKARP, [SPLASH]))
                .artifacts(root)
                .start()?;
            panic!("{marker}");
        })?;
        Ok(fs::read_to_string(path.join("failure.txt"))?)
    }
    let a = std::thread::spawn(|| report("first probe"));
    let b = std::thread::spawn(|| report("second probe"));
    let a = a.join().expect("first test thread")?;
    let b = b.join().expect("second test thread")?;
    assert!(a.contains("first probe") && !a.contains("second probe"));
    assert!(b.contains("second probe") && !b.contains("first probe"));
    Ok(())
}

#[test]
fn a_cave_encounter_reports_an_outdoor_map() -> Result<()> {
    let result = Battle::builder(mon(EEVEE, [SPLASH]), mon(MAGIKARP, [SPLASH]))
        .wild_at(WildLocation::Cave)
        .map(map::ROUTE_29)
        .artifacts(scratch())
        .start();
    let error = result.err().expect("cave on a route");
    assert!(format!("{error:#}").contains("selected map is not a cave"));
    Ok(())
}

#[test]
fn a_non_ball_action_rejects_a_critical_capture_roll() -> Result<()> {
    let mut b = Battle::builder(mon(EEVEE, [SPLASH]), mon(MAGIKARP, [SPLASH]))
        .wild()
        .artifacts(scratch())
        .start()?;
    let e = b
        .critical_capture_roll(15)
        .turn(SPLASH, SPLASH)
        .unwrap_err();
    assert!(format!("{e:#}").contains("unused critical capture rolls"));
    Ok(())
}

#[test]
fn a_failed_first_shake_rejects_an_extra_roll() -> Result<()> {
    let mut b = Battle::builder(mon(EEVEE, [SPLASH]), mon(MAGIKARP, [SPLASH]))
        .wild()
        .bag([(item::POKE_BALL, 1)])
        .artifacts(scratch())
        .start()?;
    let e = b
        .shake_rolls([255, 0])
        .turn(use_item(item::POKE_BALL), SPLASH)
        .unwrap_err();
    assert!(format!("{e:#}").contains("unused shake rolls: 1"));
    Ok(())
}

#[test]
fn a_failed_shake_report_includes_the_values_and_the_message() -> Result<()> {
    let path = failed_probe("capture report", |root| {
        let mut b = Battle::builder(mon(EEVEE, [SPLASH]), mon(MAGIKARP, [SPLASH]))
            .wild()
            .bag([(item::POKE_BALL, 1)])
            .artifacts(root)
            .start()?;
        b.critical_capture_roll(9)
            .shake_rolls([207, 208])
            .turn(use_item(item::POKE_BALL), SPLASH)?;
        panic!("capture report");
    })?;
    let trace = fs::read_to_string(path.join("trace.txt"))?;
    assert!(trace.contains("limit 0, roll 9"));
    assert!(trace.contains("Shake 1: limit 208, roll 207"));
    assert!(trace.contains("Shake 2: limit 208, roll 208"));
    let report = fs::read_to_string(path.join("failure.txt"))?;
    assert!(report.contains("It appeared to be caught!"));
    Ok(())
}

fn no_faint() -> Result<Battle> {
    Battle::builder(
        [mon(MEW, [SPLASH]).hp(41), mon(EEVEE, [SPLASH])],
        mon(SNORLAX, [DRAGON_RAGE]),
    )
    .wild()
    .artifacts(scratch())
    .start()
}

#[test]
fn an_unused_replacement_answer_is_an_error() -> Result<()> {
    let mut b = no_faint()?;
    let e = b.use_next(2).turn(SPLASH, DRAGON_RAGE).unwrap_err();
    assert!(format!("{e:#}").contains("did not ask"), "{e:#}");
    Ok(())
}

#[test]
fn an_unused_escape_answer_is_an_error() -> Result<()> {
    let mut b = no_faint()?;
    let e = b.escape_on_faint().turn(SPLASH, DRAGON_RAGE).unwrap_err();
    assert!(format!("{e:#}").contains("did not ask"), "{e:#}");
    Ok(())
}

#[test]
fn a_failed_wild_battle_includes_the_replacement_prompt() -> Result<()> {
    let path = failed_probe("replacement report", |root| {
        let mut b = Battle::builder(
            [mon(MEW, [SPLASH]).hp(40), mon(EEVEE, [SPLASH])],
            mon(SNORLAX, [DRAGON_RAGE]),
        )
        .wild()
        .artifacts(root)
        .start()?;
        b.use_next(2).turn(SPLASH, DRAGON_RAGE)?;
        panic!("replacement report");
    })?;
    check_question(&path.join("next-member.png"))?;
    let trace = fs::read_to_string(path.join("trace.txt"))?;
    assert!(trace.contains("Use next member: true"));
    let report = fs::read_to_string(path.join("failure.txt"))?;
    assert!(report.contains("Use next Pokémon?"));
    Ok(())
}

#[test]
fn guaranteed_escape_rejects_a_random_roll() -> Result<()> {
    let mut b = no_faint()?;
    let e = b.escape_roll(0).turn(Run, DRAGON_RAGE).unwrap_err();
    assert!(format!("{e:#}").contains("unused escape rolls"), "{e:#}");
    Ok(())
}

#[test]
fn a_failed_escape_report_has_the_limit_and_roll() -> Result<()> {
    let path = failed_probe("escape report", |root| {
        let mut b = Battle::builder(mon(SNORLAX, [SPLASH]), mon(JOLTEON, [SPLASH]))
            .wild()
            .artifacts(root)
            .start()?;
        b.escape_roll(44).turn(Run, SPLASH)?;
        panic!("escape report");
    })?;
    let trace = fs::read_to_string(path.join("trace.txt"))?;
    assert!(trace.contains("Escape attempt 1: limit 43, roll 44"));
    let report = fs::read_to_string(path.join("failure.txt"))?;
    assert!(report.contains("Can't escape!"));
    Ok(())
}

#[test]
fn two_wild_choices_have_separate_images_and_cursor_positions() -> Result<()> {
    let path = failed_probe("two choices", |root| {
        let mut b = Battle::builder(
            [
                mon(MAGIKARP, [SPLASH]).hp(40),
                mon(EEVEE, [SPLASH]).hp(1),
                mon(SNORLAX, [SPLASH]),
            ],
            mon(MEW, [SPIKES, DRAGON_RAGE]),
        )
        .wild()
        .artifacts(root)
        .start()?;
        b.turn(SPLASH, SPIKES)?;
        b.use_next(2)
            .escape_on_faint()
            .escape_roll(0)
            .turn(SPLASH, DRAGON_RAGE)?;
        panic!("two choices");
    })?;
    let yes = check_question(&path.join("next-member.png"))?;
    let no = check_question(&path.join("next-member-02.png"))?;
    assert_ne!(yes, no, "both images have the same cursor");
    Ok(())
}

#[test]
fn a_second_speed_tie_roll_is_unused_for_different_priorities() -> Result<()> {
    let mut b = Battle::builder(mon(MEW, [QUICK_ATTACK]), mon(MEW, [SPLASH]))
        .artifacts(scratch())
        .start()?;
    let err = b
        .speed_tie_roll(0)
        .speed_tie_roll(1)
        .turn(QUICK_ATTACK, SPLASH)
        .unwrap_err();
    assert!(
        format!("{err:#}").contains("unused Speed tie rolls"),
        "{err:#}"
    );
    Ok(())
}

#[test]
fn a_speed_tie_roll_is_unused_for_different_speeds() -> Result<()> {
    let mut b = Battle::builder(mon(MEW, [SPLASH]), mon(SNORLAX, [SPLASH]))
        .artifacts(scratch())
        .start()?;
    let err = b.speed_tie_roll(1).turn(SPLASH, SPLASH).unwrap_err();
    assert!(
        format!("{err:#}").contains("unused Speed tie rolls"),
        "{err:#}"
    );
    Ok(())
}

#[test]
fn a_speed_tie_report_has_both_priorities_and_the_roll() -> Result<()> {
    let path = failed_probe("tie report", |root| {
        let mut b = Battle::builder(mon(MEW, [QUICK_ATTACK]), mon(MEW, [QUICK_ATTACK]))
            .artifacts(root)
            .start()?;
        b.speed_tie_roll(255).turn(QUICK_ATTACK, QUICK_ATTACK)?;
        panic!("tie report");
    })?;
    let trace = fs::read_to_string(path.join("trace.txt"))?;
    assert!(trace.contains("Priority: player 1, opponent 1"));
    assert!(trace.contains("Speed tie: roll 255"));
    Ok(())
}

#[test]
fn rejects_an_accuracy_roll_of_one_hundred() -> Result<()> {
    let mut b = Battle::builder(mon(MEW, [TACKLE]), mon(SNORLAX, [SPLASH]))
        .artifacts(scratch())
        .start()?;
    let err = b
        .accuracy_roll(Player, 100)
        .turn(TACKLE, SPLASH)
        .unwrap_err();
    assert!(
        format!("{err:#}").contains("accuracy roll 100 is outside 0..100"),
        "{err:#}"
    );
    Ok(())
}

#[test]
fn an_accuracy_roll_is_unused_for_swift() -> Result<()> {
    let mut b = Battle::builder(mon(MEW, [SWIFT]), mon(SNORLAX, [SPLASH]))
        .artifacts(scratch())
        .start()?;
    let err = b.accuracy_roll(Player, 99).turn(SWIFT, SPLASH).unwrap_err();
    assert!(
        format!("{err:#}").contains("unused accuracy rolls"),
        "{err:#}"
    );
    Ok(())
}

#[test]
fn the_player_cannot_use_an_opponent_accuracy_roll() -> Result<()> {
    let mut b = Battle::builder(mon(MEW, [TACKLE]), mon(SNORLAX, [SPLASH]))
        .artifacts(scratch())
        .start()?;
    let err = b
        .accuracy_roll(Opponent, 99)
        .turn(TACKLE, SPLASH)
        .unwrap_err();
    assert!(
        format!("{err:#}").contains("unused accuracy rolls"),
        "{err:#}"
    );
    Ok(())
}

#[test]
fn an_accuracy_report_gives_the_move_limit_and_roll() -> Result<()> {
    let path = failed_probe("accuracy report", |root| {
        let mut b = Battle::builder(mon(MEW, [SCREECH]), mon(SNORLAX, [SPLASH]))
            .artifacts(root)
            .start()?;
        b.accuracy_roll(Player, 85).turn(SCREECH, SPLASH)?;
        panic!("accuracy report");
    })?;
    let trace = fs::read_to_string(path.join("trace.txt"))?;
    assert!(
        trace.contains("Accuracy: Player SCREECH, limit 85, roll 85"),
        "{trace}"
    );
    Ok(())
}

// Count the colored pixels in the HP bar of the opponent.
fn bar_pixels(pixels: &[[u8; 3]]) -> usize {
    let (rows, remainder) = pixels.as_chunks::<160>();
    assert!(remainder.is_empty());
    rows[16..24]
        .iter()
        .flat_map(|line| &line[24..72])
        .filter(|rgb| rgb[0] != rgb[1] || rgb[0] != rgb[2])
        .count()
}

#[test]
fn a_failure_preserves_both_kicks_and_their_hp_bars() -> Result<()> {
    let path = failed_probe("two kicks", |root| {
        let mut b = Battle::builder(mon(MEW, [DOUBLE_KICK]), mon(SNORLAX, [SPLASH]))
            .artifacts(root)
            .start()?;
        b.accuracy_roll(Player, 99)
            .roll_in(24, 23)
            .roll_in(24, 23)
            .turn(DOUBLE_KICK, SPLASH)?;
        panic!("two kicks");
    })?;
    let report = fs::read_to_string(path.join("failure.txt"))?;
    assert!(report.contains("Accuracy: Player DOUBLE_KICK, limit 100, roll 99"));
    assert!(report.contains("Hit 1: Player DOUBLE_KICK -> Opponent slot 1, HP 235 ->"));
    assert!(report.contains("Hit 2: Player DOUBLE_KICK -> Opponent slot 1"));
    assert_eq!(report.matches("type FIGHTING").count(), 2);
    assert!(!report.contains("Choices {"));
    let one = read_image(&path.join("hit.png"))?;
    let two = read_image(&path.join("hit-02.png"))?;
    // Compare the opponent's HP bar. A change in the text alone is insufficient.
    assert!(!path.join("before-recovery.png").exists());
    assert!(!path.join("before-recovery-02.png").exists());
    assert!(
        bar_pixels(&one) > bar_pixels(&two) && bar_pixels(&two) > 0,
        "the HP bar did not decrease between the two kicks"
    );
    Ok(())
}

#[test]
fn a_miss_does_not_keep_a_hit_from_an_earlier_turn() -> Result<()> {
    let path = failed_probe("last move misses", |root| {
        let mut b = Battle::builder(mon(MEW, [DRAGON_RAGE, AQUA_TAIL]), mon(SNORLAX, [SPLASH]))
            .artifacts(root)
            .start()?;
        b.turn(DRAGON_RAGE, SPLASH)?;
        b.accuracy_roll(Player, 90).turn(AQUA_TAIL, SPLASH)?;
        panic!("last move misses");
    })?;
    let report = fs::read_to_string(path.join("failure.txt"))?;
    assert!(report.contains("Accuracy: Player AQUA_TAIL, limit 90, roll 90"));
    assert!(!report.contains("Hit 1:"));
    assert!(!path.join("hit.png").exists());
    let trace = fs::read_to_string(path.join("trace.txt"))?;
    assert!(trace.contains("Hit 1: Player DRAGON_RAGE"));
    Ok(())
}

#[test]
fn the_report_separates_damage_from_healing() -> Result<()> {
    let path = failed_probe("oran after damage", |root| {
        let mut b = Battle::builder(
            mon(MEW, [DRAGON_RAGE]),
            mon(EEVEE, [SPLASH]).hp(100).item(item::ORAN_BERRY),
        )
        .artifacts(root)
        .start()?;
        b.turn(DRAGON_RAGE, SPLASH)?;
        panic!("oran after damage");
    })?;
    let report = fs::read_to_string(path.join("failure.txt"))?;
    assert!(report.contains("HP 100 -> 60, after items 70"), "{report}");
    assert!(report.contains("Recovery on hit 1: Opponent has 60 HP before recovery"));
    let before = read_image(&path.join("before-recovery.png"))?;
    let after = read_image(&path.join("hit.png"))?;
    assert!(bar_pixels(&before) < bar_pixels(&after));
    Ok(())
}

#[test]
fn recovery_on_the_second_hit_has_the_same_image_number() -> Result<()> {
    let path = failed_probe("second hit only", |root| {
        let mut b = Battle::builder(
            mon(KANGASKHAN, [DRAGON_RAGE]).ability(ability::PARENTAL_BOND),
            mon(EEVEE, [SPLASH]).hp(106).item(item::SITRUS_BERRY),
        )
        .artifacts(root)
        .start()?;
        b.turn(DRAGON_RAGE, SPLASH)?;
        panic!("second hit only");
    })?;
    let report = fs::read_to_string(path.join("failure.txt"))?;
    assert!(report.contains("HP 106 -> 66, after items 66"), "{report}");
    assert!(report.contains("HP 66 -> 26, after items 58"), "{report}");
    assert!(report.contains("Recovery on hit 2: Opponent has 26 HP before recovery"));
    assert!(!path.join("before-recovery.png").exists());
    let before = read_image(&path.join("before-recovery-02.png"))?;
    let after = read_image(&path.join("hit-02.png"))?;
    assert!(bar_pixels(&before) < bar_pixels(&after));
    Ok(())
}

fn reject_opening(ability: Ability, slot: u8, expected: &str) -> Result<()> {
    let team = [
        mon(TENTACOOL, [SPLASH])
            .ability(ability)
            .item(item::EJECT_PACK),
        mon(MAGIKARP, [SPLASH]).hp(0),
        mon(EEVEE, [SPLASH]),
    ];
    let foe = mon(GYARADOS, [SPLASH]).ability(ability::INTIMIDATE);
    let result = Battle::builder(team, foe)
        .send_in(Player, slot)
        .artifacts(scratch())
        .start();
    let Err(error) = result else {
        panic!("the opening selection must fail")
    };
    assert!(format!("{error:#}").contains(expected), "{error:#}");
    Ok(())
}

#[test]
fn an_opening_switch_rejects_the_active_slot() -> Result<()> {
    reject_opening(ability::LIQUID_OOZE, 1, "already active")
}

#[test]
fn an_opening_switch_rejects_a_fainted_reserve() -> Result<()> {
    reject_opening(ability::LIQUID_OOZE, 2, "has fainted")
}

#[test]
fn an_opening_switch_rejects_an_empty_slot() -> Result<()> {
    reject_opening(ability::LIQUID_OOZE, 4, "outside 1..=3")
}

#[test]
fn an_opening_switch_cannot_carry_over_to_turn_one() -> Result<()> {
    reject_opening(ability::CLEAR_BODY, 3, "unused replacement choice")
}

// A skipped action must leave a record of the test input, even if no range check occurs.
fn optional_report(value: u8) -> Result<String> {
    let path = failed_probe("optional values", |root| {
        let user = mon(MEW, [HEADBUTT]).status(Status::Paralysis);
        let mut b = Battle::builder(user, mon(SNORLAX, [SPLASH]).level(45))
            .artifacts(root)
            .start()?;
        b.optional_rolls([value])
            .optional_roll_in(100, 29)
            .turn(HEADBUTT, SPLASH)?;
        panic!("optional values");
    })?;
    Ok(fs::read_to_string(path.join("failure.txt"))?)
}

#[test]
fn the_report_lists_the_optional_values_that_the_game_used() -> Result<()> {
    let report = optional_report(64)?;
    assert!(
        report.contains("Optional values: bytes [64], ranges [(100, 29)]"),
        "{report}"
    );
    assert!(report.contains("Optional roll: 64"), "{report}");
    assert!(report.contains("Optional range: 100, roll 29"), "{report}");
    assert!(report.contains("flinched!"), "{report}");
    Ok(())
}

#[test]
fn a_skipped_roll_only_appears_in_the_list_of_supplied_values() -> Result<()> {
    let report = optional_report(63)?;
    assert!(
        report.contains("Optional values: bytes [63], ranges [(100, 29)]"),
        "{report}"
    );
    assert!(report.contains("Optional roll: 63"), "{report}");
    assert!(!report.contains("Optional range:"), "{report}");
    assert!(report.contains("fully paralyzed!"), "{report}");
    Ok(())
}

fn pickup_victory(root: &Path) -> Result<Battle> {
    let mut b = Battle::builder(
        mon(TEDDIURSA, [QUICK_ATTACK]).ability(ability::PICKUP),
        mon(MAGIKARP, [SPLASH]).level(5).hp(1),
    )
    .artifacts(root)
    .start()?;
    b.turn(QUICK_ATTACK, SPLASH)?;
    Ok(b)
}

#[test]
fn a_pickup_roll_must_be_less_than_100() -> Result<()> {
    let mut b = pickup_victory(&scratch())?;
    let e = b.roll_in(10, 0).pickup_roll(100).finish().unwrap_err();
    assert!(
        format!("{e:#}").contains("Pickup roll 100 is outside 0..100"),
        "{e:#}"
    );
    Ok(())
}

#[test]
fn a_missed_pickup_rejects_an_unused_item_roll() -> Result<()> {
    let mut b = pickup_victory(&scratch())?;
    let e = b.roll_in(10, 1).pickup_roll(0).finish().unwrap_err();
    assert!(
        format!("{e:#}").contains("unused Pickup rolls: [0]"),
        "{e:#}"
    );
    Ok(())
}

#[test]
fn a_common_pickup_rejects_an_unused_rare_byte() -> Result<()> {
    let mut b = pickup_victory(&scratch())?;
    let e = b
        .roll_in(10, 0)
        .pickup_roll(2)
        .rare_pickup_byte(128)
        .finish()
        .unwrap_err();
    assert!(
        format!("{e:#}").contains("unused rare Pickup bytes: [128]"),
        "{e:#}"
    );
    Ok(())
}

#[test]
fn pickup_cannot_use_the_next_battle_roll_for_100() -> Result<()> {
    let mut b = pickup_victory(&scratch())?;
    let e = b.roll_in(10, 0).roll_in(100, 71).finish().unwrap_err();
    assert!(
        format!("{e:#}").contains("unused BattleRandomRange values"),
        "{e:#}"
    );
    Ok(())
}

#[test]
fn the_report_records_the_rare_pickup_draw_and_offer() -> Result<()> {
    let dir = failed_probe("reward report", |root| {
        let mut b = pickup_victory(root)?;
        b.roll_in(10, 0)
            .pickup_roll(1)
            .rare_pickup_byte(128)
            .finish()?;
        panic!("reward report");
    })?;
    let report = fs::read_to_string(dir.join("failure.txt"))?;
    assert!(report.contains("Reward: slot 1, PICKUP, limit 10, roll 0"));
    assert!(report.contains("Pickup: slot 1, roll 1, override true"));
    assert!(report.contains("Pickup: slot 1, rare byte 128, override true"));
    assert!(report.contains("Reward: slot 1, offered LUCKY_EGG"));
    Ok(())
}

#[test]
fn the_report_skips_the_rare_byte_for_a_common_pickup() -> Result<()> {
    let dir = failed_probe("common reward", |root| {
        let mut b = pickup_victory(root)?;
        b.roll_in(10, 0).pickup_roll(2).finish()?;
        panic!("common reward");
    })?;
    let report = fs::read_to_string(dir.join("failure.txt"))?;
    assert!(report.contains("Pickup: slot 1, roll 2, override true"));
    assert!(!report.contains("rare byte"));
    assert!(report.contains("Reward: slot 1, offered SHINY_STONE"));
    Ok(())
}
