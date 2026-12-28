//! Match a single test run with its own failure directory.
use anyhow::{Context, Result, ensure};
use std::{
    collections::BTreeSet,
    fs,
    io::{BufRead, BufReader, Seek},
    path::Path,
};

fn failures(log: &str) -> Result<BTreeSet<&str>> {
    let mut names = BTreeSet::new();
    let mut count = None;
    for line in log.lines() {
        if let Some(result) = line.strip_prefix("test result: ") {
            ensure!(count.is_none(), "use one battle test run per log");
            let field = result
                .split(';')
                .find_map(|field| field.trim().strip_suffix(" failed"))
                .context("missing failure count")?;
            count = Some(field.parse::<usize>()?);
        } else if let Some(name) = line
            .strip_prefix("test ")
            .and_then(|l| l.strip_suffix(" ... FAILED"))
        {
            ensure!(
                !name.is_empty() && names.insert(name),
                "invalid or duplicate failure {name}"
            );
        }
    }
    ensure!(
        count.context("incomplete test log")? == names.len(),
        "the failure count does not match the test names"
    );
    Ok(names)
}

// Decode the entire frame. An incomplete file can have a valid PNG header.
fn image(data: impl BufRead + Seek) -> Result<()> {
    let mut reader = png::Decoder::new(data).read_info()?;
    let info = reader.info();
    ensure!(
        (info.width, info.height) == (160, 144),
        "expected a 160 by 144 pixel image"
    );
    let len = reader.output_buffer_size().context("invalid image size")?;
    let mut pixels = vec![0; len];
    reader.next_frame(&mut pixels)?;
    reader.finish()?;
    Ok(())
}

fn text(dir: &Path, file: &str) -> Result<String> {
    let value = fs::read_to_string(dir.join(file)).with_context(|| format!("read {file}"))?;
    ensure!(!value.trim().is_empty(), "empty {file}");
    Ok(value)
}

fn report(dir: &Path) -> Result<String> {
    let failure = text(dir, "failure.txt")?;
    let title = failure.lines().next().context("missing report header")?;
    let name = title.strip_prefix("Test: ").context("missing test name")?;
    let trace = text(dir, "trace.txt")?;
    ensure!(
        trace.lines().next() == Some(title),
        "the report and trace identify different tests"
    );
    text(dir, "messages.txt")?;
    for file in ["failure.png", "settled.png"] {
        let input = fs::File::open(dir.join(file)).with_context(|| format!("open {file}"))?;
        image(BufReader::new(input)).with_context(|| format!("decode {file}"))?;
    }
    Ok(name.to_owned())
}

pub(super) fn verify(log: &str, root: &Path) -> Result<()> {
    let failed = failures(log)?;
    let mut missing = failed.clone();
    let mut reports = 0;
    for entry in fs::read_dir(root).with_context(|| format!("read {}", root.display()))? {
        let entry = entry?;
        if !entry.file_type()?.is_dir() {
            continue;
        }
        let path = entry.path();
        let name = report(&path).with_context(|| format!("check {}", path.display()))?;
        ensure!(
            failed.contains(name.as_str()),
            "unexpected report for {name} in {}",
            path.display()
        );
        // A test can compare two or more live battles. Each one can have a report.
        missing.remove(name.as_str());
        reports += 1;
    }
    ensure!(
        missing.is_empty(),
        "no failure report for {missing:?}. Keep the Battle in scope for the assertion."
    );
    println!(
        "Verified {reports} reports for {} failed tests.",
        failed.len()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    const LOG: &str = "test a ... ok\ntest b ... FAILED\n\ntest result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out;\n";

    fn png(width: u32) -> Result<Vec<u8>> {
        let mut data = Vec::new();
        let mut encoder = png::Encoder::new(&mut data, width, 144);
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_depth(png::BitDepth::Eight);
        encoder
            .write_header()?
            .write_image_data(&vec![42; width as usize * 144 * 3])?;
        Ok(data)
    }

    #[test]
    fn read_only_failed_tests() -> Result<()> {
        assert_eq!(failures(&LOG.replace('\n', "\r\n"))?, BTreeSet::from(["b"]));
        Ok(())
    }

    #[test]
    fn reject_missing_or_duplicate_failure_lines() {
        assert!(failures("test a ... FAILED\n").is_err());
        assert!(failures(&LOG.replace("1 failed", "2 failed")).is_err());
        assert!(failures(&format!("test b ... FAILED\n{LOG}")).is_err());
    }

    #[test]
    fn decode_a_full_frame() -> Result<()> {
        image(Cursor::new(png(160)?))
    }

    #[test]
    fn reject_an_incomplete_frame_and_an_incorrect_size() -> Result<()> {
        let bytes = png(160)?;
        assert!(image(Cursor::new(&bytes[..bytes.len() / 2])).is_err());
        assert!(image(Cursor::new(png(161)?)).is_err());
        Ok(())
    }

    #[test]
    fn require_both_images_and_the_matching_report() -> Result<()> {
        let root = std::env::temp_dir().join(format!(
            "pc-suite-reports-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_nanos()
        ));
        fs::create_dir(&root)?;
        let dir = root.join("b");
        let result = (|| -> Result<()> {
            assert!(verify(LOG, &root).is_err());
            fs::create_dir(&dir)?;
            fs::write(dir.join("failure.txt"), "Test: b\nerror")?;
            fs::write(dir.join("trace.txt"), "Test: a\ntrace")?;
            fs::write(dir.join("messages.txt"), "Turn 1\n")?;
            fs::write(dir.join("failure.png"), png(160)?)?;
            assert!(
                report(&dir)
                    .unwrap_err()
                    .to_string()
                    .contains("different tests")
            );
            fs::write(dir.join("trace.txt"), "Test: b\ntrace")?;
            assert!(verify(LOG, &root).is_err());
            fs::write(dir.join("settled.png"), png(160)?)?;
            verify(LOG, &root)?;
            fs::write(dir.join("messages.txt"), "")?;
            assert!(verify(LOG, &root).is_err());
            Ok(())
        })();
        fs::remove_dir_all(&root)?;
        result
    }
}
