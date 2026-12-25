//! The kit's calls the app replaces with `wish_ui`'s, checked in the sources
//! of the app and of `wish-ui` (their examples too). Comments are not read.
//!
//! - A button without fill is `ButtonExt::quiet`, never the kit's `.ghost()`:
//!   the kit presses a ghost button with the filled buttons' colour (the
//!   theme's `button.active`), a flash that hides the button's text on a
//!   dark surface.
//! - A dialog opens with `wish_ui::open_dialog`, never the kit's
//!   `window.open_dialog`, which paints it with the page's colour and a
//!   border instead of the dialog surface.

use std::fs;
use std::path::{Path, PathBuf};

fn sources(path: &Path, files: &mut Vec<PathBuf>) {
    if path.is_dir() {
        for entry in fs::read_dir(path).unwrap() {
            sources(&entry.unwrap().path(), files);
        }
    } else if path.extension().is_some_and(|e| e == "rs") {
        files.push(path.to_owned());
    }
}

/// Every line of the app's and `wish-ui`'s sources containing `pattern`,
/// outside comments and outside the files in `allowed`.
fn lines_with(pattern: &str, allowed: &[&str]) -> Vec<String> {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut files = Vec::new();
    for dir in [
        "wish-app/src",
        "wish-app/examples",
        "wish-ui/src",
        "wish-ui/examples",
    ] {
        sources(&crates.join(dir), &mut files);
    }
    assert!(!files.is_empty());
    let mut found = Vec::new();
    for file in files {
        // Forward slashes on every system, as `allowed` writes them.
        let name = file
            .strip_prefix(&crates)
            .unwrap()
            .display()
            .to_string()
            .replace('\\', "/");
        if allowed.iter().any(|allowed| name == *allowed) {
            continue;
        }
        let text = fs::read_to_string(&file).unwrap();
        for (number, line) in text.lines().enumerate() {
            if line.trim_start().starts_with("//") {
                continue;
            }
            if line.contains(pattern) {
                found.push(format!("crates/{name}:{}", number + 1));
            }
        }
    }
    found
}

#[test]
fn no_button_presses_with_the_filled_buttons_colour() {
    let found = lines_with(".ghost()", &[]);
    assert!(
        found.is_empty(),
        "a ghost button flashes the filled buttons' colour when pressed; use wish_ui's ButtonExt::quiet:\n{}",
        found.join("\n")
    );
}

#[test]
fn every_dialog_opens_on_the_dialog_surface() {
    let found = lines_with(".open_dialog(", &["wish-ui/src/components/controls.rs"]);
    assert!(
        found.is_empty(),
        "the kit paints a dialog with the page's colour and a border; open it with wish_ui::open_dialog:\n{}",
        found.join("\n")
    );
}
