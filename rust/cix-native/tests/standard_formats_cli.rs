use std::io::Write;
use std::process::{Command, Stdio};

fn run(binary: &str, args: &[&str], input: &[u8]) -> std::process::Output {
    let mut child = Command::new(binary)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input).unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn explicit_standard_format_roundtrips_without_cix_envelope() {
    let input = b"CLI standard stream\n".repeat(500);
    let encoded = run(
        env!("CARGO_BIN_EXE_cix"),
        &["--output-format", "gzip", "-c", "-"],
        &input,
    );
    assert!(
        encoded.status.success(),
        "{}",
        String::from_utf8_lossy(&encoded.stderr)
    );
    assert!(encoded.stdout.starts_with(b"\x1f\x8b"));
    assert!(!encoded.stdout.starts_with(b"CIX"));
    let decoded = run(
        env!("CARGO_BIN_EXE_uncix"),
        &["--input-format", "gzip", "-c", "-"],
        &encoded.stdout,
    );
    assert!(
        decoded.status.success(),
        "{}",
        String::from_utf8_lossy(&decoded.stderr)
    );
    assert_eq!(decoded.stdout, input);
    let tested = run(
        env!("CARGO_BIN_EXE_uncix"),
        &["--input-format", "gzip", "-t", "-"],
        &encoded.stdout,
    );
    assert!(
        tested.status.success(),
        "{}",
        String::from_utf8_lossy(&tested.stderr)
    );
}

// UIF-1553: source-only, opt-in stock bzip2 interoperability fixture.
// Before explicitly running this ignored test, the host must record the native
// revision/toolchain, verify the stock bzip2 executable's package/digest and the
// CIX-linked libbz2 provider, and set CIX_TEST_BZIP2 to its absolute path.
// No PATH fallback or downloaded provider is permitted. The banner check pins
// the expected upstream version; it does not replace host integrity checks.
#[test]
#[ignore = "requires host-pinned stock bzip2 1.0.8 and native libbz2 provider"]
fn stock_bzip2_cross_decoder_restores_exact_bytes_both_ways() {
    let binary = std::env::var_os("CIX_TEST_BZIP2")
        .expect("set CIX_TEST_BZIP2 to the host-verified stock bzip2 1.0.8 executable");
    let binary = std::path::PathBuf::from(binary);
    assert!(binary.is_absolute(), "CIX_TEST_BZIP2 must be absolute");
    assert!(binary.is_file(), "CIX_TEST_BZIP2 must name a file");

    let stock = |args: &[&str], input: &[u8]| {
        let mut child = Command::new(&binary)
            .args(args)
            // bzip2 otherwise prepends options from these environment variables.
            .env_remove("BZIP")
            .env_remove("BZIP2")
            .env("LC_ALL", "C")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("start the pinned stock bzip2");
        child.stdin.take().unwrap().write_all(input).unwrap();
        let output = child.wait_with_output().unwrap();
        assert!(
            output.status.success(),
            "stock bzip2 {args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        output
    };
    // Verify the selected tool before any interoperability operation.
    let version = stock(&["--help"], b"");
    assert!(
        String::from_utf8_lossy(&version.stderr).contains(
            "bzip2, a block-sorting file compressor.  Version 1.0.8, 13-Jul-2019."
        ),
        "expected stock bzip2 1.0.8; got: {}",
        String::from_utf8_lossy(&version.stderr)
    );

    // Reuse the synthetic bytes from standard_magic_and_cross_decoder_contracts.
    // All data stays in pipes; no fixture files or shared resources are changed.
    let input = b"cross decoder input".repeat(100);
    let encoded = run(
        env!("CARGO_BIN_EXE_cix"),
        &["--output-format", "bzip2", "-c", "-"],
        &input,
    );
    assert!(
        encoded.status.success(),
        "{}",
        String::from_utf8_lossy(&encoded.stderr)
    );
    assert!(encoded.stdout.starts_with(b"BZh"));
    assert!(!encoded.stdout.starts_with(b"CIX"));
    let restored = stock(&["-d", "-c"], &encoded.stdout);
    assert_eq!(restored.stdout, input, "CIX -> stock bzip2");

    let stock_encoded = stock(&["-6", "-c"], &input);
    assert!(stock_encoded.stdout.starts_with(b"BZh6"));
    let restored = run(
        env!("CARGO_BIN_EXE_uncix"),
        &["--input-format", "bzip2", "-c", "-"],
        &stock_encoded.stdout,
    );
    assert!(
        restored.status.success(),
        "{}",
        String::from_utf8_lossy(&restored.stderr)
    );
    assert_eq!(restored.stdout, input, "stock bzip2 -> CIX");
}

#[test]
fn small_standard_memory_fails_before_large_buffer_admission() {
    let result = run(
        env!("CARGO_BIN_EXE_cix"),
        &["--output-format", "gzip", "--memory", "1KiB", "-c", "-"],
        b"x",
    );
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("standard"));
}

#[test]
fn raw_deflate_requires_explicit_input_format_and_cix_overrides_are_rejected() {
    let input = b"explicit format";
    let encoded = run(
        env!("CARGO_BIN_EXE_cix"),
        &["--output-format", "deflate", "-c", "-"],
        input,
    );
    assert!(encoded.status.success());
    let guessed = run(env!("CARGO_BIN_EXE_uncix"), &["-c", "-"], &encoded.stdout);
    assert!(!guessed.status.success());
    let conflict = run(
        env!("CARGO_BIN_EXE_cix"),
        &["--output-format", "gzip", "--route", "lz", "-c", "-"],
        input,
    );
    assert!(!conflict.status.success());
    assert!(String::from_utf8_lossy(&conflict.stderr).contains("standard formats conflict"));
}
