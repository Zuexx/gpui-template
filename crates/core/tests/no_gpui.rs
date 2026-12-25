use std::collections::BTreeSet;
use std::process::Command;

#[test]
fn core_does_not_depend_on_gpui() {
    let core = env!("CARGO_PKG_NAME");
    let output = Command::new(env!("CARGO"))
        .args(["tree", "--package", core, "--edges", "normal,build,dev"])
        .args(["--all-features", "--target", "all", "--prefix", "none"])
        .arg("--locked")
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    let tree = String::from_utf8(output.stdout).unwrap();
    let packages: BTreeSet<&str> = tree
        .lines()
        .filter_map(|line| line.split_whitespace().next())
        .collect();
    assert!(packages.contains(core), "unexpected output: {tree}");

    let gpui: BTreeSet<&str> = packages
        .into_iter()
        .filter(|name| name.starts_with("gpui") && *name != core)
        .collect();
    assert!(
        gpui.is_empty(),
        "{core} must stay free of GPUI so its logic can be tested and reused without a window. \
         Move the code that needs {gpui:?} to crates/app."
    );
}
