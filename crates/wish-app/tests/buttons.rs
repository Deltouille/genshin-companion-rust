//! The app's controls go through `wish_ui`, checked in the app's sources
//! (its examples too). Comments are not read.
//!
//! `wish_ui` draws its buttons, fields, pickers, tabs, pagers, dialogs and
//! the other controls on HeroGPUI's, with the app's sizes and colours, and
//! keeps their builders when a HeroGPUI release renames its own. So the app
//! never names those HeroGPUI components: only what `wish_ui` has no stand-in
//! for (the theme's tokens, the platform, a popover, a table, a scrollbar).

use std::fs;
use std::path::{Path, PathBuf};

/// HeroGPUI's components the app reaches through `wish_ui` instead.
const THROUGH_WISH_UI: &[&str] = &[
    "Button",
    "ButtonGroup",
    "CloseButton",
    "ToggleButton",
    "ToggleButtonGroup",
    "Input",
    "InputState",
    "TextField",
    "SearchField",
    "Select",
    "ComboBox",
    "Autocomplete",
    "Dropdown",
    "Modal",
    "AlertDialog",
    "Drawer",
    "Sheet",
    "Tabs",
    "Pagination",
    "Switch",
    "Slider",
    "RadioGroup",
    "Tooltip",
    "Spinner",
    "Link",
    "ProgressBar",
    "Chip",
    "Icon",
    "IconName",
];

fn sources(path: &Path, files: &mut Vec<PathBuf>) {
    if path.is_dir() {
        for entry in fs::read_dir(path).unwrap() {
            sources(&entry.unwrap().path(), files);
        }
    } else if path.extension().is_some_and(|e| e == "rs") {
        files.push(path.to_owned());
    }
}

/// The names a source imports or uses from `herogpui`: each `herogpui::Name`
/// and every name in a `use herogpui::{…};`.
fn herogpui_names(text: &str) -> Vec<String> {
    let code: String = text
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n");
    let mut names = Vec::new();
    let mut rest = code.as_str();
    while let Some(at) = rest.find("herogpui::") {
        rest = &rest[at + "herogpui::".len()..];
        if let Some(list) = rest.strip_prefix('{') {
            let end = list.find('}').unwrap_or(list.len());
            names.extend(
                list[..end]
                    .split(',')
                    .map(|name| name.split_whitespace().next().unwrap_or("").to_owned()),
            );
        } else {
            let name: String = rest
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            names.push(name);
        }
    }
    names
}

#[test]
fn the_app_uses_wish_uis_controls() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    for dir in ["src", "examples", "tests"] {
        sources(&crates.join(dir), &mut files);
    }
    assert!(!files.is_empty());
    let mut found = Vec::new();
    // Not this file, whose own test names a few.
    for file in files
        .iter()
        .filter(|file| !file.ends_with("tests/buttons.rs"))
    {
        let text = fs::read_to_string(file).unwrap();
        for name in herogpui_names(&text) {
            if THROUGH_WISH_UI.contains(&name.as_str()) {
                found.push(format!("{}: herogpui::{name}", file.display()));
            }
        }
    }
    assert!(
        found.is_empty(),
        "use wish_ui's control instead of HeroGPUI's (it keeps the app's look and builders):\n{}",
        found.join("\n")
    );
}

#[test]
fn names_are_read_from_paths_and_lists() {
    let names =
        herogpui_names("use herogpui::{Popover, Button as B};\nlet _ = herogpui::Modal::new();");
    assert_eq!(names, ["Popover", "Button", "Modal"]);
}
