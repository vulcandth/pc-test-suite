//! Match a single test run with its own failure directory.
use anyhow::{Context, Result, ensure};
use std::{
    collections::{BTreeMap, BTreeSet},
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
fn image(data: impl BufRead + Seek) -> Result<Vec<u8>> {
    let mut reader = png::Decoder::new(data).read_info()?;
    let info = reader.info();
    ensure!(
        (info.width, info.height) == (160, 144),
        "expected a 160 by 144 pixel image"
    );
    ensure!(
        info.color_type == png::ColorType::Rgb && info.bit_depth == png::BitDepth::Eight,
        "expected an RGB screenshot"
    );
    let len = reader.output_buffer_size().context("invalid image size")?;
    let mut pixels = vec![0; len];
    reader.next_frame(&mut pixels)?;
    reader.finish()?;
    Ok(pixels)
}

fn text(dir: &Path, file: &str) -> Result<String> {
    let value = fs::read_to_string(dir.join(file)).with_context(|| format!("read {file}"))?;
    ensure!(!value.trim().is_empty(), "empty {file}");
    Ok(value)
}

fn screenshot(dir: &Path, file: &str) -> Result<Vec<u8>> {
    let input = fs::File::open(dir.join(file)).with_context(|| format!("open {file}"))?;
    image(BufReader::new(input)).with_context(|| format!("decode {file}"))
}

fn visible(pixels: &[u8]) -> bool {
    let (rgb, _) = pixels.as_chunks::<3>();
    rgb.iter().any(|pixel| pixel != &rgb[0])
}

fn displayed(dir: &Path, file: &str) -> Result<Vec<u8>> {
    let pixels = screenshot(dir, file)?;
    ensure!(visible(&pixels), "blank {file}");
    Ok(pixels)
}

// Check each frame that the trace promises, including early turns and repeated choices.
fn check_history(dir: &Path, trace: &str) -> Result<usize> {
    let mut seen = BTreeSet::new();
    let mut messages = 0;
    for entry in trace.lines().filter_map(|line| line.strip_prefix("Frame ")) {
        let (number, file) = entry.split_once(": ").context("missing frame name")?;
        number.parse::<u64>().context("invalid frame number")?;
        let stem = file.strip_suffix(".png").context("invalid frame type")?;
        ensure!(
            !stem.is_empty()
                && stem
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
                && !matches!(stem, "failure" | "settled"),
            "invalid frame name {file}"
        );
        ensure!(seen.insert(file), "duplicate frame {file}");
        if stem.starts_with("message-") {
            messages += 1;
            ensure!(
                file == format!("message-{messages:02}.png"),
                "unexpected message number in {file}"
            );
            displayed(dir, file)?;
        } else {
            screenshot(dir, file)?;
        }
    }
    Ok(messages)
}

fn check_frames(dir: &Path, trace: &str) -> Result<()> {
    let messages = check_history(dir, trace)?;
    let stopped = trace.lines().any(|line| {
        line.starts_with("Failure: ") && line.contains("emulator stopped (Fault) at PC=")
    }) && trace
        .lines()
        .any(|line| line.starts_with("CpuSnapshot {") && line.contains("faulted: true"))
        && trace.lines().any(|line| {
            line.starts_with("No delayed image: ") && line.contains("emulator stopped (Fault)")
        });
    if stopped && !dir.join("settled.png").try_exists()? {
        // A faulted CPU cannot run DelayFrames. Require two real images.
        displayed(dir, "failure.png")?;
        ensure!(messages > 0, "no message before the CPU fault");
    } else {
        let failure = screenshot(dir, "failure.png")?;
        let settled = screenshot(dir, "settled.png")?;
        // The game can clear the LCD at battle exit. Keep evidence from before the exit.
        ensure!(
            visible(&failure) || visible(&settled) || messages > 0,
            "both final images are blank and there is no message image"
        );
    }
    Ok(())
}

#[derive(Debug)]
enum Console {
    Player,
    Opponent,
}

fn report(dir: &Path) -> Result<(String, Option<Console>)> {
    let failure = text(dir, "failure.txt")?;
    let title = failure.lines().next().context("missing report header")?;
    let name = title.strip_prefix("Test: ").context("missing test name")?;
    let trace = text(dir, "trace.txt")?;
    ensure!(
        trace.lines().next() == Some(title),
        "the report and trace identify different tests"
    );
    text(dir, "messages.txt")?;
    check_frames(dir, &trace)?;
    let role = match trace
        .lines()
        .find_map(|line| line.strip_prefix("Link console: "))
    {
        Some("Player") => Some(Console::Player),
        Some("Opponent") => Some(Console::Opponent),
        Some(other) => anyhow::bail!("unknown link console {other}"),
        None => None,
    };
    ensure!(
        role.is_some() || !name.starts_with("link::"),
        "missing link console for {name}"
    );
    if trace.lines().any(|line| line == "Link cleanup complete") {
        ensure!(role.is_some(), "missing console for the link result");
        let result = displayed(dir, "link-result.png")?;
        let record = displayed(dir, "link-record.png")?;
        ensure!(result != record, "identical link result and record screens");
    }
    Ok((name.to_owned(), role))
}

pub(super) fn verify(log: &str, root: &Path) -> Result<()> {
    let failed = failures(log)?;
    let mut missing = failed.clone();
    let mut reports = 0;
    let mut pairs = BTreeMap::<String, [usize; 2]>::new();
    for entry in fs::read_dir(root).with_context(|| format!("read {}", root.display()))? {
        let entry = entry?;
        if !entry.file_type()?.is_dir() {
            continue;
        }
        let path = entry.path();
        let (name, role) = report(&path).with_context(|| format!("check {}", path.display()))?;
        ensure!(
            failed.contains(name.as_str()),
            "unexpected report for {name} in {}",
            path.display()
        );
        // A test can compare two or more live battles. Each one can have a report.
        missing.remove(name.as_str());
        if let Some(console) = role {
            pairs.entry(name).or_default()[console as usize] += 1;
        }
        reports += 1;
    }
    for (name, [a, b]) in pairs {
        ensure!(
            a == b,
            "incomplete link reports for {name}. Found {a} Player and {b} Opponent reports"
        );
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
    use std::{
        io::{Cursor, ErrorKind},
        path::PathBuf,
        sync::atomic::{AtomicUsize, Ordering},
    };

    const LOG: &str = "test a ... ok\ntest b ... FAILED\n\ntest result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out;\n";

    fn png(width: u32) -> Result<Vec<u8>> {
        encode(width, false)
    }

    fn encode(width: u32, visible: bool) -> Result<Vec<u8>> {
        let mut pixels = vec![42; width as usize * 144 * 3];
        if visible {
            pixels[0] = 255;
        }
        let mut data = Vec::new();
        let mut encoder = png::Encoder::new(&mut data, width, 144);
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.write_header()?.write_image_data(&pixels)?;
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
        image(Cursor::new(png(160)?)).map(drop)
    }

    #[test]
    fn reject_an_incomplete_frame_and_an_incorrect_size() -> Result<()> {
        let bytes = png(160)?;
        assert!(image(Cursor::new(&bytes[..bytes.len() / 2])).is_err());
        assert!(image(Cursor::new(png(161)?)).is_err());
        Ok(())
    }

    fn in_scratch(test: impl FnOnce(&Path) -> Result<()>) -> Result<()> {
        // Parallel tests can read the same system time on Windows.
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let parent = std::env::temp_dir();
        let root = loop {
            let id = NEXT.fetch_add(1, Ordering::Relaxed);
            let path = parent.join(format!("pc-suite-reports-{}-{id}", std::process::id()));
            match fs::create_dir(&path) {
                Ok(()) => break path,
                Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e.into()),
            }
        };
        let result = test(&root);
        fs::remove_dir_all(&root)?;
        result
    }

    #[test]
    fn overlapping_reports_have_separate_directories() -> Result<()> {
        in_scratch(|first| {
            let file = first.join("trace.txt");
            fs::write(&file, "first")?;
            in_scratch(|second| {
                assert_ne!(first, second);
                assert!(!second.join("trace.txt").exists());
                Ok(())
            })?;
            assert_eq!(fs::read_to_string(file)?, "first");
            Ok(())
        })
    }

    #[test]
    fn check_each_recorded_image_including_repeated_choices() -> Result<()> {
        in_scratch(|root| {
            let trace = "Frame 12: evolution.png\nFrame 300: evolution-02.png\n";
            let data = encode(160, true)?;
            fs::write(root.join("evolution.png"), &data)?;
            let last = root.join("evolution-02.png");
            assert!(check_history(root, trace).is_err());
            fs::write(&last, &data[..data.len() / 2])?;
            assert!(check_history(root, trace).is_err());
            fs::write(&last, &data)?;
            assert_eq!(check_history(root, trace)?, 0);
            for bad in [
                "Frame 301: evolution.png",
                "Frame 302: ../test.png",
                "Frame x: test.png",
            ] {
                assert!(check_history(root, &format!("{trace}{bad}")).is_err());
            }
            Ok(())
        })
    }

    #[test]
    fn blank_exit_images_need_a_visible_message() -> Result<()> {
        in_scratch(|root| {
            for file in ["failure.png", "settled.png", "message-01.png"] {
                fs::write(root.join(file), png(160)?)?;
            }
            let trace = "Frame 300: message-01.png\n";
            assert!(check_frames(root, "").is_err());
            assert!(check_frames(root, trace).is_err());
            let visible = encode(160, true)?;
            fs::write(root.join("message-01.png"), &visible)?;
            check_frames(root, trace)?;
            fs::write(root.join("message-03.png"), &visible)?;
            assert!(check_frames(root, &format!("{trace}Frame 305: message-03.png")).is_err());
            fs::write(root.join("settled.png"), &visible)?;
            check_frames(root, "")
        })
    }

    #[test]
    fn a_cpu_fault_requires_the_final_frame_and_last_message() -> Result<()> {
        in_scratch(|root| {
            let trace = "Failure: after CheckSpeed: emulator stopped (Fault) at PC=ce19 SP=c0f4\n\
                CpuSnapshot { faulted: true }\n\
                Frame 400: message-01.png\nFrame 464: message-02.png\n\
                No delayed image: calling DelayFrames: emulator stopped (Fault) at PC=0d9d\n";
            let visible = encode(160, true)?;
            fs::write(root.join("failure.png"), &visible)?;
            fs::write(root.join("message-01.png"), &visible)?;
            assert!(check_frames(root, trace).is_err());
            fs::write(root.join("message-02.png"), png(160)?)?;
            assert!(check_frames(root, trace).is_err());
            fs::write(root.join("message-02.png"), &visible)?;
            check_frames(root, trace)?;
            for missing in [
                "Failure:",
                "CpuSnapshot",
                "faulted: true",
                "No delayed image:",
            ] {
                assert!(check_frames(root, &trace.replace(missing, "")).is_err());
            }
            fs::write(root.join("failure.png"), png(160)?)?;
            assert!(check_frames(root, trace).is_err());
            Ok(())
        })
    }

    #[test]
    fn require_both_link_consoles() -> Result<()> {
        in_scratch(|root| {
            let log = LOG.replace("test b ", "test link::b ");
            let setup = |name: &str| -> Result<PathBuf> {
                let dir = root.join(name);
                fs::create_dir(&dir)?;
                fs::write(dir.join("failure.txt"), "Test: link::b\nerror")?;
                fs::write(
                    dir.join("trace.txt"),
                    "Test: link::b\nLink console: Player\n",
                )?;
                fs::write(dir.join("messages.txt"), "Turn 1\n")?;
                for file in ["failure.png", "settled.png"] {
                    fs::write(dir.join(file), encode(160, true)?)?;
                }
                Ok(dir)
            };
            setup("one")?;
            assert!(verify(&log, root).is_err());
            let dir = setup("two")?;
            assert!(verify(&log, root).is_err());
            let trace = dir.join("trace.txt");
            fs::write(&trace, "Test: link::b\n")?;
            assert!(verify(&log, root).is_err());
            fs::write(&trace, "Test: link::b\nLink console: Opponent\n")?;
            verify(&log, root)?;
            fs::write(
                &trace,
                "Test: link::b\nLink console: Opponent\nLink cleanup complete\n",
            )?;
            assert!(verify(&log, root).is_err());
            fs::write(dir.join("link-result.png"), png(160)?)?;
            fs::write(dir.join("link-record.png"), png(160)?)?;
            assert!(
                format!("{:#}", verify(&log, root).unwrap_err()).contains("blank link-result.png")
            );
            Ok(())
        })
    }

    #[test]
    fn require_both_images_and_the_matching_report() -> Result<()> {
        in_scratch(|root| {
            let dir = root.join("b");
            assert!(verify(LOG, root).is_err());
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
            assert!(verify(LOG, root).is_err());
            fs::write(dir.join("settled.png"), encode(160, true)?)?;
            verify(LOG, root)?;
            fs::write(dir.join("messages.txt"), "")?;
            assert!(verify(LOG, root).is_err());
            Ok(())
        })
    }
}
