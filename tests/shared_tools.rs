//! What this repository uses from unfolded-tabletop is one merged revision everywhere, and the
//! window's Bevy is one version with the family's repair to its graphics. Both checks are
//! unfolded-tabletop's own. They read the manifests and `Cargo.lock` as they are, so hosted CI
//! runs them without building Bevy.

use std::path::{Path, PathBuf};

use unfolded_dev_tools::{bevy_version, shared_pins};

/// The window's Bevy. ADR 0001 of unfolded-tabletop keeps every game on one version.
const BEVY: &str = "0.20.1";

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn lockfile() -> String {
    std::fs::read_to_string(root().join("Cargo.lock")).expect("Cargo.lock")
}

/// Every manifest of the repository that names unfolded-tabletop, outside build output.
fn manifests(folder: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(folder).expect("a folder") {
        let path = entry.expect("an entry").path();
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        if path.is_dir() && !path.is_symlink() {
            if name != "target" && !name.starts_with('.') {
                found.extend(manifests(&path));
            }
        } else if name == "Cargo.toml" {
            let text = std::fs::read_to_string(&path).expect("a manifest");
            if text.to_lowercase().contains(shared_pins::REPOSITORY) {
                found.push(path);
            }
        }
    }
    found.sort();
    found
}

#[test]
fn every_shared_package_and_the_patch_name_one_full_commit() {
    let manifests = manifests(root());
    let named: Vec<&Path> = manifests
        .iter()
        .map(|path| path.strip_prefix(root()).expect("a path in the repository"))
        .collect();
    let expected = ["Cargo.toml", "window/Cargo.toml"];
    assert_eq!(named, expected.map(Path::new), "the manifests that name it");
    match shared_pins::check_files(&manifests) {
        Ok(summary) => println!("{summary}"),
        Err(failure) => panic!("{failure}"),
    }
}

/// The shared check passes a lockfile without Bevy, having compared nothing. So its summary has
/// to name the window's version and the patch.
#[test]
fn the_lockfile_holds_one_bevy_with_the_shared_patch() {
    let summary = bevy_version::check_file(root().join("Cargo.lock"));
    let summary = summary.unwrap_or_else(|failure| panic!("{failure}"));
    println!("{summary}");
    assert!(summary.contains(&format!(": Bevy {BEVY} in ")), "{summary}");
    let patched = format!(", with wgpu-hal from {}", shared_pins::REPOSITORY);
    assert!(summary.ends_with(&patched), "{summary}");
    let wgpu = "[[package]]\nname = \"wgpu\"\nversion = \"30.0.2\"\n";
    assert_eq!(lockfile().matches(wgpu).count(), 1, "wgpu 30.0.2");
}

#[test]
fn the_check_refuses_this_lockfile_without_the_patch_or_with_a_second_bevy() {
    let lockfile = lockfile();
    let second = format!(
        "{lockfile}\n[[package]]\nname = \"bevy\"\nversion = \"0.20.999\"\nsource = \
         \"registry+https://github.com/rust-lang/crates.io-index\"\n"
    );
    let refused = bevy_version::check("Cargo.lock", &second).expect_err("two versions of Bevy");
    assert!(refused.contains("bevy is at 2 versions"), "{refused}");

    let hal = "name = \"wgpu-hal\"\nversion = \"30.0.2\"\nsource = \"";
    let (before, after) = lockfile.split_once(hal).expect("wgpu-hal 30.0.2");
    let (_, after) = after.split_once('"').expect("the end of its source");
    let registry = "registry+https://github.com/rust-lang/crates.io-index";
    let unpatched = format!("{before}{hal}{registry}\"{after}");
    let refused = bevy_version::check("Cargo.lock", &unpatched);
    println!("{}", refused.expect_err("wgpu-hal from the registry"));
}
