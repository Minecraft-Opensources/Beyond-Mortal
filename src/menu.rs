//! The in-game settings menu, built from vanilla dialogs so no client mod is needed.
//! Dialogs are written as JSON, which SNBT reads.
use crate::config::{self, CATEGORIES, PAGES, Page};

pub const OPEN: &str = "beyond_mortal:open";
pub const SAVE: &str = "beyond_mortal:save";
pub const RESET: &str = "beyond_mortal:reset";

fn quote(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

fn open_button(label: &str, page: &str) -> String {
    format!(
        r#"{{"label":{},"action":{{"type":"minecraft:custom","id":"{OPEN}","payload":{{"page":"{page}"}}}}}}"#,
        quote(label)
    )
}

fn dialog(title: &str, inputs: &[String], actions: &[String], columns: u8) -> String {
    format!(
        r#"{{"type":"minecraft:multi_action","title":{},"inputs":[{}],"actions":[{}],"columns":{columns},"exit_action":{{"label":"Close"}}}}"#,
        quote(title),
        inputs.join(","),
        actions.join(",")
    )
}

fn main_menu() -> String {
    let buttons: Vec<String> = CATEGORIES
        .iter()
        .map(|(id, title)| {
            // The general category is a single page.
            open_button(title, id)
        })
        .collect();
    dialog("Beyond Mortal settings", &[], &buttons, 1)
}

fn category(id: &str, title: &str) -> String {
    let mut buttons: Vec<String> = PAGES
        .iter()
        .filter(|p| p.category == id)
        .map(|p| {
            let state = if config::enabled(p.id) { "ON" } else { "OFF" };
            open_button(&format!("{}: {state}", p.title), p.id)
        })
        .collect();
    buttons.push(open_button("Back", "main"));
    dialog(title, &[], &buttons, 2)
}

fn slider(key: &str, label: &str, value: i32, min: i32, max: i32) -> String {
    if (min, max) == (0, 1) {
        return format!(
            r#"{{"type":"minecraft:boolean","key":"{key}","label":{},"initial":{}}}"#,
            quote(label),
            value != 0
        );
    }
    format!(
        r#"{{"type":"minecraft:number_range","key":"{key}","label":{},"start":{min},"end":{max},"step":1,"initial":{value}}}"#,
        quote(label)
    )
}

fn settings(page: &Page) -> String {
    let mut inputs = Vec::new();
    if page.id != "general" {
        inputs.push(slider("enabled", "Enabled", config::get(page.id, "enabled"), 0, 1));
    }
    if page.levels > 1 {
        let value = config::get(page.id, "max_level");
        inputs.push(slider("max_level", "Highest working level", value, 1, page.levels));
    }
    for f in page.fields {
        inputs.push(slider(f.key, f.label, config::get(page.id, f.key), f.min, f.max));
    }
    let back = if page.id == "general" { "main" } else { page.category };
    let save = format!(
        r#"{{"label":"Save","action":{{"type":"minecraft:dynamic/custom","id":"{SAVE}","additions":{{"page":"{}"}}}}}}"#,
        page.id
    );
    let reset = format!(
        r#"{{"label":"Defaults","action":{{"type":"minecraft:custom","id":"{RESET}","payload":{{"page":"{}"}}}}}}"#,
        page.id
    );
    dialog(page.title, &inputs, &[save, reset, open_button("Back", back)], 3)
}

/// The dialog for "main", a category or a page.
pub fn build(name: &str) -> String {
    if let Some((id, title)) = CATEGORIES.iter().find(|c| c.0 == name && c.0 != "general") {
        return category(id, title);
    }
    config::find(name).map_or_else(main_menu, settings)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_dialog_parses() {
        let names = CATEGORIES.iter().map(|c| c.0).chain(PAGES.iter().map(|p| p.id));
        for name in names.chain(["main"]) {
            assert!(mod_api::parse_snbt(&build(name)).is_ok(), "{name}");
        }
    }
}
