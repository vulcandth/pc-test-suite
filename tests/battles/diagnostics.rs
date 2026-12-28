use pc_test_suite::prelude::*;
use std::{
    fs,
    io::BufReader,
    panic,
    path::{Path, PathBuf},
    time::SystemTime,
};

fn scratch() -> PathBuf {
    let stamp = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("target/diagnostics/{stamp}"))
}

fn check_image(path: &Path) -> Result<()> {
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
    Ok(())
}

fn failed_probe(
    expected: &str,
    test: impl FnOnce(&Path) -> Result<()> + panic::UnwindSafe,
) -> Result<PathBuf> {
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
    let mut dirs = fs::read_dir(&root)?;
    let dir = dirs.next().expect("no failure files")?.path();
    assert!(dirs.next().is_none(), "duplicate failure files");
    Ok(dir)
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
