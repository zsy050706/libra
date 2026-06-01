use std::fs;
use std::path::Path;
use std::process::Command;

#[test]
fn test_stats_counts_extensions() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    fs::write(dir.join("a.txt"), "hello").unwrap();
    fs::write(dir.join("b.rs"), "fn main() {}").unwrap();
    fs::write(dir.join("no_ext_file"), "no ext").unwrap();
    fs::create_dir(dir.join("target")).unwrap();
    fs::write(dir.join("target/x.txt"), "hidden").unwrap();

    let libra = Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/debug/libra.exe");
    let out = Command::new(libra)
        .args(["stats"])
        .current_dir(dir)
        .output()
        .expect("run libra stats");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("txt"));
    assert!(stdout.contains("rs"));
    assert!(stdout.contains("no_extension"));
    assert!(!stdout.contains("target"));
}