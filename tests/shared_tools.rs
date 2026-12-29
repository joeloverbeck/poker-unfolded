//! What this repository uses from unfolded-tabletop is one merged revision everywhere, and the
//! window's Bevy is one version with the family's repair to its graphics. Both checks are
//! unfolded-tabletop's own. They read the manifests and `Cargo.lock` as they are, so hosted CI
//! runs them without building Bevy.

mod files;

use std::path::{Path, PathBuf};

use files::{files_of_the_repository, read, root};
use unfolded_dev_tools::{bevy_version, shared_pins};

/// The window's Bevy. ADR 0001 of unfolded-tabletop keeps every game on one version.
const BEVY: &str = "0.20.1";

fn lockfile() -> String {
    read("Cargo.lock")
}

/// Every manifest of the repository that names unfolded-tabletop.
fn manifests() -> Vec<PathBuf> {
    files_of_the_repository(|path| {
        path.ends_with("Cargo.toml") && read(path).to_lowercase().contains(shared_pins::REPOSITORY)
    })
}

#[test]
fn every_shared_package_and_the_patch_name_one_full_commit() {
    let named = manifests();
    let expected = [
        "Cargo.toml",
        "files/Cargo.toml",
        "live-seats/Cargo.toml",
        "next-picture/Cargo.toml",
        "scripted-members/Cargo.toml",
        "side-pot/Cargo.toml",
        "window/Cargo.toml",
    ];
    assert_eq!(named, expected.map(Path::new), "the manifests that name it");
    let manifests: Vec<PathBuf> = named.iter().map(|path| root().join(path)).collect();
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
