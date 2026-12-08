use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

static SEQ: AtomicUsize = AtomicUsize::new(0);

fn temp(name: &str) -> PathBuf {
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!("gedcomgraph-{}-{n}-{name}", std::process::id()))
}

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_gedcomgraph"))
        .args(args)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("run binary")
}

fn sample(path: &PathBuf) {
    fs::write(
        path,
        "0 HEAD\n0 @I1@ INDI\n1 NAME Ada /Lovelace/\n1 SEX F\n0 TRLR\n",
    )
    .expect("write fixture");
}

#[test]
fn cli_text_summary_reports_layout() {
    let out = run(&["example.ged"]);
    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("file example.ged"));
    assert!(text.contains("fulcrum"));
    assert!(text.contains("nodes"));
    assert!(text.contains("lines"));
    assert!(text.contains("generation"));
}

#[test]
fn cli_writes_svg_for_requested_person() {
    let input = temp("in.ged");
    let output = temp("out.svg");
    sample(&input);
    let out = run(&[
        input.to_str().expect("path"),
        output.to_str().expect("path"),
        "4",
        "I1",
    ]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let svg = fs::read_to_string(&output).expect("read svg");
    assert!(svg.starts_with("<svg"));
    assert!(svg.contains("Ada"));
    let _ = fs::remove_file(input);
    let _ = fs::remove_file(output);
}

#[test]
fn cli_unknown_person_warns_and_falls_back() {
    let input = temp("in.ged");
    sample(&input);
    let out = run(&[input.to_str().expect("path"), "ZZZ"]);
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("not found"));
    let _ = fs::remove_file(input);
}

#[test]
fn cli_empty_file_exits_with_failure() {
    let input = temp("empty.ged");
    fs::write(&input, "").expect("write empty file");
    let out = run(&[input.to_str().expect("path")]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("no people"));
    let _ = fs::remove_file(input);
}

#[test]
fn cli_rejects_non_positive_scale() {
    let input = temp("in.ged");
    let output = temp("out.svg");
    sample(&input);
    let out = run(&[
        input.to_str().expect("path"),
        output.to_str().expect("path"),
        "-1",
    ]);
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("scale must be a positive number"));
    assert!(!output.exists());
    let _ = fs::remove_file(input);
}

#[test]
fn cli_rejects_png_output() {
    let input = temp("in.ged");
    let output = temp("out.png");
    sample(&input);
    let out = run(&[
        input.to_str().expect("path"),
        output.to_str().expect("path"),
    ]);
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("png output removed"));
    let _ = fs::remove_file(input);
}

#[test]
fn cli_rejects_svg_input() {
    let input = temp("in.svg");
    fs::write(&input, "<svg/>").expect("write svg");
    let out = run(&[input.to_str().expect("path")]);
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("input must be a .ged file"));
    let _ = fs::remove_file(input);
}
