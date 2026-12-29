//! Cargo starts this test program directly. Each process uses its own run directory.
#![forbid(unsafe_code)]

fn main() -> anyhow::Result<()> {
    // Cargo starts test programs in their package directory. Resolve the user's
    // game files, saved lists and artifact paths from the test suite root.
    std::env::set_current_dir(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))?;
    let code = battle_runs::execute()?;
    if code != 0 {
        std::process::exit(code);
    }
    Ok(())
}
