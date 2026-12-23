use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// Run the real binary with these arguments.
fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_feedback"))
        .args(args)
        .output()
        .expect("the binary should start")
}

/// Write a fixture under a name no other test uses, so tests can run in parallel.
fn fixture(name: &str, bytes: &[u8]) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("feedback-m17-{name}.txt"));
    std::fs::write(&path, bytes).expect("the fixture should be written");
    path
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).expect("the output should be UTF-8")
}

#[test]
fn reports_for_the_acceptance_inputs() {
    let cases = [
        (
            "outline",
            "More labs\nmore Rust labs\n",
            "2",
            "total=5 distinct=3\nlabs 2\nmore 2\n",
        ),
        ("empty", "", "5", "total=0 distinct=0\n"),
        ("blank", "  \n\t\n", "5", "total=0 distinct=0\n"),
        (
            "punctuation",
            "Rust rust RUST!",
            "5",
            "total=3 distinct=2\nrust 2\nrust! 1\n",
        ),
        ("limit-one", "go rust", "1", "total=2 distinct=2\ngo 1\n"),
    ];
    for (name, content, top, want) in cases {
        let path = fixture(name, content.as_bytes());
        let out = run(&[path.to_str().unwrap(), "--top", top]);
        assert_eq!(text(&out.stdout), want, "stdout for {name}");
        assert_eq!(text(&out.stderr), "", "stderr for {name}");
        assert_eq!(out.status.code(), Some(0), "status for {name}");
    }
}

#[test]
fn usage_errors_exit_2_with_an_empty_stdout() {
    let cases: [(&[&str], &str); 3] = [
        (&["comments.txt", "--top", "0"], "0"),
        (&["comments.txt", "--top", "x"], "x"),
        (&[], "usage:"),
    ];
    for (args, must_name) in cases {
        let out = run(args);
        assert_eq!(out.status.code(), Some(2), "status for {args:?}");
        assert_eq!(text(&out.stdout), "", "stdout for {args:?}");
        assert!(text(&out.stderr).contains(must_name), "stderr for {args:?}");
    }
}

#[test]
fn a_missing_file_exits_1_and_names_the_path() {
    let out = run(&["no-such-file.txt"]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(text(&out.stdout), "");
    assert!(text(&out.stderr).contains("no-such-file.txt"));
}

#[test]
fn mixed_case_accented_text_folds_to_one_token() {
    let path = fixture("accents", "CAFÉ café".as_bytes());
    let out = run(&[path.to_str().unwrap(), "--top", "8"]);
    assert_eq!(text(&out.stdout), "total=2 distinct=1\ncafé 2\n");
    assert_eq!(out.status.code(), Some(0));
}

#[test]
fn invalid_utf8_exits_1_and_names_the_path() {
    let path = fixture("bad-utf8", &[0x66, 0xff, 0x6f]);
    let shown = path.to_str().unwrap();
    let out = run(&[shown]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(text(&out.stdout), "");
    assert!(text(&out.stderr).contains(shown));
}

#[test]
fn min_count_filters_rows_and_keeps_totals() {
    let cases = [
        (
            "min-outline",
            "More labs\nmore Rust labs\n",
            "3",
            "total=5 distinct=3\n",
        ),
        (
            "min-two",
            "go go rust rust python",
            "2",
            "total=5 distinct=3\ngo 2\nrust 2\n",
        ),
        (
            "min-one",
            "go go rust",
            "1",
            "total=3 distinct=2\ngo 2\nrust 1\n",
        ),
    ];
    for (name, content, min, want) in cases {
        let path = fixture(name, content.as_bytes());
        let out = run(&[path.to_str().unwrap(), "--min-count", min]);
        assert_eq!(text(&out.stdout), want, "stdout for {name}");
        assert_eq!(out.status.code(), Some(0), "status for {name}");
    }
}

#[test]
fn min_count_works_with_top_in_either_order() {
    let path = fixture("min-and-top", b"go go rust rust python");
    let shown = path.to_str().unwrap();
    let want = "total=5 distinct=3\ngo 2\n";
    for args in [
        [shown, "--min-count", "2", "--top", "1"],
        [shown, "--top", "1", "--min-count", "2"],
    ] {
        let out = run(&args);
        assert_eq!(text(&out.stdout), want, "stdout for {args:?}");
        assert_eq!(out.status.code(), Some(0), "status for {args:?}");
    }
}

#[test]
fn a_bad_min_count_is_a_usage_error() {
    let cases: [(&[&str], &str); 3] = [
        (&["comments.txt", "--min-count", "0"], "0"),
        (&["comments.txt", "--min-count", "x"], "x"),
        (&["comments.txt", "--min-count"], "--min-count"),
    ];
    for (args, must_name) in cases {
        let out = run(args);
        assert_eq!(out.status.code(), Some(2), "status for {args:?}");
        assert_eq!(text(&out.stdout), "", "stdout for {args:?}");
        assert!(text(&out.stderr).contains(must_name), "stderr for {args:?}");
    }
}
