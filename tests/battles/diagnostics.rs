use pc_test_suite::prelude::*;
use std::{fs, io::BufReader, panic, path::PathBuf, time::SystemTime};

fn scratch() -> PathBuf {
    let stamp = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("target/diagnostics/{stamp}"))
}

#[test]
fn failed_assertion_captures_a_rendered_lcd_frame() -> Result<()> {
    let root = scratch();
    let result = panic::catch_unwind(|| -> Result<()> {
        let mut b = Battle::builder(mon(EEVEE, [GROWL]), mon(MAGIKARP, [SPLASH]))
            .artifacts(&root)
            .start()?;
        b.turn(GROWL, SPLASH)?;
        // Deliberate test failure, caught here to exercise normal assertion unwinding.
        assert_eq!(b.opponent().stage(Attack), 99, "diagnostic probe");
        Ok(())
    });
    if let Ok(early_return) = result {
        early_return?;
        panic!("diagnostic probe should have failed");
    }
    let dir = fs::read_dir(&root)?.next().unwrap()?.path();
    for name in ["before.png", "after-first.png", "before-residual.png"] {
        assert!(dir.join(name).is_file(), "missing {name}");
    }
    let file = BufReader::new(fs::File::open(dir.join("failure.png"))?);
    let mut reader = png::Decoder::new(file).read_info()?;
    let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
    let image = reader.next_frame(&mut pixels)?;
    assert_eq!((image.width, image.height), (160, 144));
    let (rgb, _) = pixels.as_chunks::<3>();
    assert!(rgb.iter().any(|pixel| pixel != &rgb[0]), "blank screenshot");
    let log = fs::read_to_string(dir.join("trace.txt"))?;
    assert!(log.contains("Turn 1: Move(GROWL) vs Move(SPLASH)"));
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
