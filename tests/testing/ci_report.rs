//! `TestReport::save_artifacts`: the report and the diff files of failures
//! land in the artifacts directory. `TestReport::write_summary`: the GitHub
//! step summary is appended to, not replaced

use revue::testing::{CiEnvironment, CiProvider, TestReport};
use serial_test::serial;
use std::fs;
use std::path::Path;

fn ci_with_artifacts(dir: &Path) -> CiEnvironment {
    CiEnvironment {
        provider: CiProvider::Local,
        is_ci: false,
        branch: None,
        commit: None,
        pr_number: None,
        build_number: None,
        artifacts_dir: dir.to_path_buf(),
    }
}

/// File names in `dir`, sorted
fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

#[test]
fn test_save_artifacts_copies_diff_files() {
    let src = tempfile::tempdir().unwrap();
    let out = tempfile::tempdir().unwrap();
    let diff = src.path().join("button.diff");
    fs::write(&diff, "diff body").unwrap();

    let mut report = TestReport::new();
    report.add_passed("ok");
    report.add_failed_with_diff("button", "mismatch", &diff);
    // A missing diff file is skipped
    report.add_failed_with_diff("gone", "mismatch", src.path().join("gone.diff"));
    report
        .save_artifacts(&ci_with_artifacts(out.path()))
        .unwrap();

    assert_eq!(names(out.path()), ["button.diff", "visual-test-report.md"]);
    assert_eq!(
        fs::read_to_string(out.path().join("button.diff")).unwrap(),
        "diff body"
    );
}

#[test]
fn test_save_artifacts_skips_an_existing_diff_path_without_a_file_name() {
    // `dir/..` and `/` exist but have no file name to copy to (#1584)
    let src = tempfile::tempdir().unwrap();
    let out = tempfile::tempdir().unwrap();
    let diff = src.path().join("table.diff");
    fs::write(&diff, "table").unwrap();
    let parent = src.path().join("sub");
    fs::create_dir(&parent).unwrap();

    let mut report = TestReport::new();
    report.add_failed_with_diff("dotdot", "mismatch", parent.join(".."));
    report.add_failed_with_diff("root", "mismatch", "/");
    report.add_failed_with_diff("table", "mismatch", &diff);
    report
        .save_artifacts(&ci_with_artifacts(out.path()))
        .unwrap();

    // The paths without a name are skipped; the one after them is copied
    assert_eq!(names(out.path()), ["table.diff", "visual-test-report.md"]);
    assert_eq!(
        fs::read_to_string(out.path().join("table.diff")).unwrap(),
        "table"
    );
}

#[test]
fn test_save_artifacts_writes_nothing_when_all_passed() {
    let out = tempfile::tempdir().unwrap();
    let artifacts = out.path().join("artifacts");
    let mut report = TestReport::new();
    report.add_passed("ok");
    report
        .save_artifacts(&ci_with_artifacts(&artifacts))
        .unwrap();
    assert!(!artifacts.exists());
}

// =========================================================================
// write_summary: GitHub step summary (#1745)
// =========================================================================

fn github_ci() -> CiEnvironment {
    CiEnvironment {
        provider: CiProvider::GitHubActions,
        is_ci: true,
        branch: None,
        commit: None,
        pr_number: None,
        build_number: None,
        artifacts_dir: std::env::temp_dir(),
    }
}

/// Run `f` with `GITHUB_STEP_SUMMARY` and `GITHUB_OUTPUT` pointing at the
/// given files, restoring both afterwards (on a real runner they are set, and
/// `write_summary` must not write into the job's own files)
fn with_github_files(summary: &Path, output: &Path, f: impl FnOnce()) {
    let saved: Vec<(&str, Option<std::ffi::OsString>)> = ["GITHUB_STEP_SUMMARY", "GITHUB_OUTPUT"]
        .into_iter()
        .map(|k| (k, std::env::var_os(k)))
        .collect();
    std::env::set_var("GITHUB_STEP_SUMMARY", summary);
    std::env::set_var("GITHUB_OUTPUT", output);
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f));
    for (k, v) in saved {
        match v {
            Some(v) => std::env::set_var(k, v),
            None => std::env::remove_var(k),
        }
    }
    if let Err(e) = result {
        std::panic::resume_unwind(e);
    }
}

const SUMMARY_HEAD: &str = "# Visual Regression Test Results\n\n**Status:** ✅ Passed\n\n";

#[test]
#[serial]
fn test_write_summary_appends_to_an_existing_step_summary() {
    let dir = tempfile::tempdir().unwrap();
    let summary = dir.path().join("summary.md");
    let output = dir.path().join("output");
    fs::write(&summary, "earlier step\n").unwrap();

    let mut report = TestReport::new();
    report.add_passed("ok");
    with_github_files(&summary, &output, || report.write_summary(&github_ci()));

    let content = fs::read_to_string(&summary).unwrap();
    let rest = content
        .strip_prefix("earlier step\n")
        .unwrap_or_else(|| panic!("earlier summary lost: {content:?}"));
    assert!(rest.starts_with(SUMMARY_HEAD), "{rest:?}");
    assert!(rest.contains("| Total | 1 |\n| Passed | 1 |\n| Failed | 0 |\n"));
    assert_eq!(
        fs::read_to_string(&output).unwrap(),
        "passed=1\nfailed=0\ntotal=1\n"
    );
}

#[test]
#[serial]
fn test_write_summary_twice_keeps_both_reports() {
    let dir = tempfile::tempdir().unwrap();
    let summary = dir.path().join("summary.md");
    let output = dir.path().join("output");

    let mut report = TestReport::new();
    report.add_passed("ok");
    with_github_files(&summary, &output, || {
        report.write_summary(&github_ci());
        report.write_summary(&github_ci());
    });

    let content = fs::read_to_string(&summary).unwrap();
    // The first call creates the file, the second appends a second report
    assert!(content.starts_with(SUMMARY_HEAD), "{content:?}");
    assert_eq!(content.matches(SUMMARY_HEAD).count(), 2, "{content:?}");
}

#[test]
#[serial]
fn test_write_summary_outside_github_leaves_the_step_summary_alone() {
    let dir = tempfile::tempdir().unwrap();
    let summary = dir.path().join("summary.md");
    let output = dir.path().join("output");
    fs::write(&summary, "earlier step\n").unwrap();

    let mut report = TestReport::new();
    report.add_passed("ok");
    with_github_files(&summary, &output, || {
        report.write_summary(&ci_with_artifacts(dir.path()))
    });

    assert_eq!(fs::read_to_string(&summary).unwrap(), "earlier step\n");
    assert!(!output.exists());
}
