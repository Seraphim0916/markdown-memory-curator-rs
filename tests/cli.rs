#![forbid(unsafe_code)]

use std::process::Command;

const PROGRAM: &str = env!("CARGO_BIN_EXE_markdown-memory-curator-rs");

#[test]
fn usage() {
    let out = Command::new(PROGRAM).arg("--help").output().unwrap();
    assert!(out.status.success());
    assert!(String::from_utf8(out.stdout).unwrap().contains("approve"));
}

use std::{fs, path::Path};

fn vault() -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "vault-{}-{}",
        std::process::id(),
        std::thread::current().name().unwrap()
    ));
    fs::create_dir(&dir).unwrap();
    dir
}

fn run(dir: &Path, args: &[&str], success: bool) -> String {
    let output = Command::new(PROGRAM)
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap();
    assert_eq!(output.status.success(), success, "{output:?}");
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn review_selectively_backup_and_repeat() {
    let tmp = vault();
    let dir = tmp.as_path();
    fs::create_dir(dir.join("notes")).unwrap();
    let note = dir.join("notes/a.md");
    let original = "# Daily\n- task\n- task\n";
    fs::write(&note, original).unwrap();
    fs::write(dir.join("CHANGELOG.md"), "- v1\n- v1\n").unwrap();
    let proposed = run(dir, &["nightly"], true);
    assert_eq!(run(dir, &["status"], true), proposed);
    assert!(proposed.contains("pending=2"));
    assert_eq!(fs::read_to_string(&note).unwrap(), original);
    let id = proposed
        .lines()
        .find(|s| s.contains("notes/a.md"))
        .unwrap()
        .split('\t')
        .next()
        .unwrap();
    let output = run(dir, &["approve", id], true);
    assert!(output.contains("pending=1"));
    assert_eq!(fs::read_to_string(&note).unwrap(), "# Daily\n- task\n");
    assert_eq!(
        fs::read_to_string(dir.join(format!(".curator/backups/{id}.md"))).unwrap(),
        original
    );
    assert_eq!(run(dir, &["propose"], true), run(dir, &["status"], true));
    run(dir, &["approve", id], false);
}

#[test]
fn stale_or_unknown_selection_cannot_write() {
    let tmp = vault();
    let dir = tmp.as_path();
    let file = dir.join("note.md");
    fs::write(&file, "Yes\n\nYes\n").unwrap();
    let out = run(dir, &["propose"], true);
    let id = out.split('\t').next().unwrap();
    run(dir, &["approve", id, "missing"], false);
    fs::write(&file, "new edit").unwrap();
    run(dir, &["approve", id], false);
    assert_eq!(fs::read_to_string(file).unwrap(), "new edit");
    assert!(!dir.join(".curator/backups").exists());
}

#[test]
fn backup_conflict_preserves_original() {
    let tmp = vault();
    let dir = tmp.as_path();
    fs::write(dir.join("a.md"), "- A\n- A\n").unwrap();
    let out = run(dir, &["propose"], true);
    let id = out.split('\t').next().unwrap();
    let backups = dir.join(".curator/backups");
    fs::create_dir(&backups).unwrap();
    fs::write(backups.join(format!("{id}.md")), "unrelated").unwrap();
    run(dir, &["approve", id], false);
    assert_eq!(fs::read_to_string(dir.join("a.md")).unwrap(), "- A\n- A\n");
}

#[cfg(unix)]
#[test]
fn ignores_symlinks_and_hidden_directories() {
    let tmp = vault();
    let dir = tmp.as_path();
    fs::create_dir(dir.join(".hidden")).unwrap();
    fs::write(dir.join(".hidden/source.md"), "- A\n- A\n").unwrap();
    std::os::unix::fs::symlink(".hidden/source.md", dir.join("copy.md")).unwrap();
    assert_eq!(run(dir, &["propose"], true), "pending=0\n");
}
