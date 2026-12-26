//! The module host (AUDIT A1, task R.15.2): what the owner chose for each
//! module, what is in effect, and the two commands of the Modules page. The
//! choice of each module is stored; the table and the rules are in
//! `tracker_base::modules`. The services that start and stop come with the
//! modules' own tasks: [`apply`] is where they plug in.

use rusqlite::Connection;
use serde::Serialize;
use tauri::{AppHandle, Manager};
use tracker_base::modules::{
    ModuleDef, ModuleId, ModuleSet, Step, TABLE, in_effect, missing_need, switch_steps,
};
use tracker_store::settings::module_setting;

use crate::Tracker;
use crate::commands::{CmdResult, CommandError, blocking};

/// One row of the Modules page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "ModuleInfo"))]
pub struct ModuleDto {
    pub key: String,
    pub name: String,
    /// What the owner chose.
    pub chosen: bool,
    /// What is running: chosen, and everything it needs is running.
    pub in_effect: bool,
    /// The name of the first need that is off; the reason the switch is
    /// greyed out.
    pub blocked_by: Option<String>,
}

/// What the owner chose: the stored switches, and for the overlay its own
/// `overlay.enabled`.
fn chosen(conn: &Connection) -> CmdResult<ModuleSet> {
    let mut set = ModuleSet::EMPTY;
    for def in &TABLE {
        let on = match module_setting(def.id) {
            Some(setting) => setting.read(conn)?,
            None => tracker_overlay::settings::load(conn)?.enabled,
        };
        set = set.with(def.id, on);
    }
    Ok(set)
}

/// The modules in effect when the app starts, from what is stored. If it
/// cannot be read, everything runs: no signal is lost for a failed read.
pub fn initial(conn: &Connection) -> ModuleSet {
    match chosen(conn) {
        Ok(set) => in_effect(set),
        Err(e) => {
            tracing::warn!(error = %e, "module choices not read; all modules on");
            ModuleSet::all()
        }
    }
}

/// The rows of the page: the modules that have a switch at run time.
fn rows(chosen: ModuleSet) -> Vec<ModuleDto> {
    rows_of(TABLE.iter().filter(|d| d.switchable), chosen)
}

fn rows_of<'a>(defs: impl Iterator<Item = &'a ModuleDef>, chosen: ModuleSet) -> Vec<ModuleDto> {
    let effect = in_effect(chosen);
    let row = |d: &ModuleDef| ModuleDto {
        key: d.key.to_owned(),
        name: d.name.to_owned(),
        chosen: chosen.contains(d.id),
        in_effect: effect.contains(d.id),
        blocked_by: missing_need(d.id, effect).map(|n| n.def().name.to_owned()),
    };
    defs.map(row).collect()
}

/// The module with this switch, if the page may change it.
fn switchable(key: &str) -> CmdResult<ModuleId> {
    let found = TABLE.iter().find(|d| d.key == key && d.switchable);
    found
        .map(|d| d.id)
        .ok_or_else(|| CommandError::InvalidArgument("no such module switch".into()))
}

/// Stores the choice for `id` and returns the modules in effect before and
/// after.
fn choose(conn: &Connection, id: ModuleId, on: bool) -> CmdResult<(ModuleSet, ModuleSet)> {
    let before = chosen(conn)?;
    let setting = module_setting(id)
        .ok_or_else(|| CommandError::InvalidArgument("this module has its own switch".into()))?;
    setting.write(conn, on)?;
    Ok((in_effect(before), in_effect(before.with(id, on))))
}

/// Does each step, in order. The sources of Sound, Microphone, Fullscreen and
/// Gamepad need nothing but the set that the sampler reads; the Browser (its
/// pipe and registration) and Video (the status) have their steps here, the
/// overlay adds its own with its task.
fn apply(app: &AppHandle, steps: &[Step]) {
    // A status sent after `bye` would tell the extension it is back.
    let browser_off = steps.iter().any(|s| s.id == ModuleId::Browser && !s.on);
    for step in steps {
        tracing::info!(module = %step.id, on = step.on, "module switched");
        match step.id {
            ModuleId::Browser => crate::browser::switch(app, step.on),
            // The extension learns it from the status and stops watching.
            ModuleId::Video if !browser_off => crate::browser::broadcast_status(app),
            // What was recorded while it was off.
            ModuleId::Categories if step.on => crate::categories::refresh_in_background(app),
            _ => {}
        }
    }
}

/// Fails with `module_off` if `id` is not among the modules `in_effect`.
fn require_in(in_effect: ModuleSet, id: ModuleId) -> CmdResult<()> {
    if in_effect.contains(id) {
        return Ok(());
    }
    Err(CommandError::ModuleOff(format!(
        "the {} module is off",
        id.def().name
    )))
}

/// A command of a module calls this first: if the module is off (chosen off,
/// or a need of it is), the command answers `module_off` and does nothing.
pub fn require(app: &AppHandle, id: ModuleId) -> CmdResult<()> {
    let set = app
        .try_state::<Tracker>()
        .map_or_else(ModuleSet::all, |t| t.modules.get());
    require_in(set, id)
}

/// The modules with a switch, with what is chosen and what is in effect.
#[tauri::command]
pub async fn modules_get(app: AppHandle) -> CmdResult<Vec<ModuleDto>> {
    blocking(app, |app| {
        let tracker = app.state::<Tracker>();
        let conn = tracker.live_reader()?;
        Ok(rows(chosen(&conn)?))
    })
    .await
}

/// Switches the module `key` on or off, now, and returns the new rows.
#[tauri::command]
pub async fn modules_set(app: AppHandle, key: String, on: bool) -> CmdResult<Vec<ModuleDto>> {
    blocking(app, move |app| {
        let id = switchable(&key)?;
        let tracker = app.state::<Tracker>();
        let (before, after) = tracker.change(|conn| choose(conn, id, on))?;
        // The sampler reads this at its next tick; a sample already taken is
        // never rewritten.
        tracker.modules.set(after);
        apply(app, &switch_steps(before, after));
        let conn = tracker.live_reader()?;
        Ok(rows(chosen(&conn)?))
    })
    .await
}

#[cfg(test)]
mod tests {
    use tracker_store::open_in_memory;

    use super::*;

    #[test]
    fn a_database_from_before_has_everything_on_that_was_on() {
        let conn = open_in_memory().expect("db");
        let set = chosen(&conn).expect("read");
        // Today's overlay switch is off by default, all the others are on.
        assert_eq!(set, ModuleSet::all().with(ModuleId::Overlay, false));
        tracker_overlay::settings::SETTINGS
            .iter()
            .find(|s| s.key() == "overlay.enabled")
            .expect("in the table")
            .write_json(&conn, true.into())
            .expect("write");
        assert_eq!(chosen(&conn).expect("read"), ModuleSet::all());
    }

    #[test]
    fn a_choice_is_kept_and_the_effect_follows_the_needs() {
        let conn = open_in_memory().expect("db");
        let (before, after) = choose(&conn, ModuleId::Sound, false).expect("choose");
        assert!(before.contains(ModuleId::Background) && !after.contains(ModuleId::Background));
        // Background was never switched off: the choice stays, the effect
        // comes back with Sound.
        let set = chosen(&conn).expect("read");
        assert!(set.contains(ModuleId::Background) && !set.contains(ModuleId::Sound));
        let (_, back) = choose(&conn, ModuleId::Sound, true).expect("choose");
        assert!(back.contains(ModuleId::Background));
    }

    #[test]
    fn the_app_starts_with_what_was_switched_off_still_off() {
        let conn = open_in_memory().expect("db");
        assert_eq!(
            initial(&conn),
            ModuleSet::all().with(ModuleId::Overlay, false)
        );
        choose(&conn, ModuleId::Sound, false).expect("choose");
        let started = initial(&conn);
        assert!(!started.contains(ModuleId::Sound));
        assert!(!started.contains(ModuleId::Background), "it needs Sound");
        assert!(started.contains(ModuleId::Microphone));
    }

    #[test]
    fn the_overlay_has_no_switch_here() {
        let conn = open_in_memory().expect("db");
        let e = choose(&conn, ModuleId::Overlay, true).expect_err("refused");
        assert_eq!(e.code(), "invalid_argument");
    }

    #[test]
    fn only_modules_with_a_switch_are_listed_and_only_those_can_be_set() {
        assert!(TABLE.iter().filter(|d| d.switchable).count() == rows(ModuleSet::all()).len());
        for def in TABLE.iter().filter(|d| !d.switchable) {
            assert!(switchable(def.key).is_err(), "{}", def.key);
        }
        assert!(switchable("no_such_module").is_err());
    }

    #[test]
    fn a_command_of_each_module_answers_module_off_when_it_is_off() {
        let all = ModuleSet::all();
        for def in &TABLE {
            assert!(require_in(all, def.id).is_ok(), "{} on", def.key);
            let off = require_in(in_effect(all.with(def.id, false)), def.id);
            let e = off.expect_err(def.key);
            assert_eq!(e.code(), "module_off", "{}", def.key);
        }
    }

    #[test]
    fn a_module_whose_need_is_off_answers_module_off_too() {
        let set = in_effect(ModuleSet::all().with(ModuleId::Browser, false));
        assert_eq!(
            require_in(set, ModuleId::Video).expect_err("video").code(),
            "module_off"
        );
        assert!(
            require_in(set, ModuleId::Sound).is_ok(),
            "Sound only uses the browser"
        );
    }

    #[test]
    fn a_row_tells_what_is_chosen_what_runs_and_what_blocks_it() {
        let chosen = ModuleSet::all().with(ModuleId::Browser, false);
        let all = rows_of(TABLE.iter(), chosen);
        let video = all.iter().find(|r| r.key == "video").expect("row");
        assert!(video.chosen && !video.in_effect);
        assert_eq!(video.blocked_by.as_deref(), Some("Browser"));
        let browser = all.iter().find(|r| r.key == "browser").expect("row");
        assert!(!browser.chosen && !browser.in_effect);
        assert_eq!(browser.blocked_by, None);
        let sound = all.iter().find(|r| r.key == "sound").expect("row");
        assert!(sound.in_effect, "sound only uses the browser");
    }
}
