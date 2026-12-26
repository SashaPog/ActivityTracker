//! The modules that can be switched off (`docs/ARCHITECTURE.md` §10,
//! task R.15.2): the table with what each needs and uses, the function that
//! says which are in effect, and the order of switching. Plain values only;
//! the settings and the services that start and stop are elsewhere.

use std::fmt;
use std::sync::atomic::{AtomicU16, Ordering};

/// A module. The core (window, input, privacy gate) is not one: it is always on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ModuleId {
    Browser,
    Video,
    Sound,
    Microphone,
    Fullscreen,
    Gamepad,
    Background,
    Overlay,
    Categories,
    Reports,
}

/// One row of the table.
#[derive(Debug)]
pub struct ModuleDef {
    pub id: ModuleId,
    /// The setting is `modules.<key>` (the overlay keeps `overlay.enabled`).
    pub key: &'static str,
    pub name: &'static str,
    /// Without these the module is off.
    pub needs: &'static [ModuleId],
    /// Optional: the module works without them, with less.
    pub uses: &'static [ModuleId],
    /// The Modules page lists it, because the app can really switch it at
    /// run time. Each module's task sets it.
    pub switchable: bool,
}

use ModuleId::{
    Background, Browser, Categories, Fullscreen, Gamepad, Microphone, Overlay, Reports, Sound,
    Video,
};

/// The table. A module comes after everything it needs.
pub const TABLE: [ModuleDef; 10] = [
    switchable(def(Browser, "browser", "Browser", &[], &[])),
    switchable(def(Video, "video", "Video", &[Browser], &[])),
    switchable(def(Sound, "sound", "Sound", &[], &[Browser])),
    switchable(def(Microphone, "microphone", "Microphone", &[], &[])),
    switchable(def(Fullscreen, "fullscreen", "Fullscreen", &[], &[])),
    switchable(def(Gamepad, "gamepad", "Gamepad", &[], &[])),
    switchable(def(
        Background,
        "background",
        "Background layers",
        &[Sound],
        &[Browser],
    )),
    def(Overlay, "overlay", "Overlay", &[], &[Browser]),
    switchable(def(Categories, "categories", "Categories", &[], &[])),
    switchable(def(Reports, "reports", "Reports", &[], &[Categories])),
];

const fn def(
    id: ModuleId,
    key: &'static str,
    name: &'static str,
    needs: &'static [ModuleId],
    uses: &'static [ModuleId],
) -> ModuleDef {
    ModuleDef {
        id,
        key,
        name,
        needs,
        uses,
        switchable: false,
    }
}

/// `def` with a switch on the Modules page.
const fn switchable(def: ModuleDef) -> ModuleDef {
    ModuleDef {
        switchable: true,
        ..def
    }
}

impl ModuleId {
    /// Its row; a test checks that the table is in the order of the enum.
    pub const fn def(self) -> &'static ModuleDef {
        match self {
            Browser => &TABLE[0],
            Video => &TABLE[1],
            Sound => &TABLE[2],
            Microphone => &TABLE[3],
            Fullscreen => &TABLE[4],
            Gamepad => &TABLE[5],
            Background => &TABLE[6],
            Overlay => &TABLE[7],
            Categories => &TABLE[8],
            Reports => &TABLE[9],
        }
    }

    const fn bit(self) -> u16 {
        1 << self as u16
    }
}

impl fmt::Display for ModuleId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.def().key)
    }
}

/// A set of modules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash)]
pub struct ModuleSet(u16);

impl ModuleSet {
    pub const EMPTY: Self = Self(0);

    /// Every module.
    pub fn all() -> Self {
        TABLE.iter().fold(Self::EMPTY, |s, d| s.with(d.id, true))
    }

    pub fn contains(self, id: ModuleId) -> bool {
        self.0 & id.bit() != 0
    }

    #[must_use]
    pub fn with(self, id: ModuleId, on: bool) -> Self {
        Self(if on {
            self.0 | id.bit()
        } else {
            self.0 & !id.bit()
        })
    }

    /// The members, in the order of the table.
    pub fn iter(self) -> impl Iterator<Item = ModuleId> {
        TABLE
            .iter()
            .map(|d| d.id)
            .filter(move |id| self.contains(*id))
    }
}

/// The modules in effect, shared by the module host, which sets it, and the
/// sampler, which reads it every tick without locking (as `PauseSwitch`).
#[derive(Debug)]
pub struct ModuleSwitch(AtomicU16);

impl ModuleSwitch {
    pub fn new(set: ModuleSet) -> Self {
        Self(AtomicU16::new(set.0))
    }

    pub fn get(&self) -> ModuleSet {
        ModuleSet(self.0.load(Ordering::Acquire))
    }

    pub fn set(&self, set: ModuleSet) {
        self.0.store(set.0, Ordering::Release);
    }
}

impl Default for ModuleSwitch {
    fn default() -> Self {
        Self::new(ModuleSet::all())
    }
}

impl FromIterator<ModuleId> for ModuleSet {
    fn from_iter<I: IntoIterator<Item = ModuleId>>(ids: I) -> Self {
        ids.into_iter().fold(Self::EMPTY, |s, id| s.with(id, true))
    }
}

/// The modules in effect for what the owner `chosen`: a chosen module whose
/// need is not in effect is off, and so is whatever needs that one. The
/// choices themselves stay as they are, so a module comes back when its need
/// does.
pub fn in_effect(chosen: ModuleSet) -> ModuleSet {
    let mut now = chosen;
    loop {
        let next = now
            .iter()
            .filter(|id| id.def().needs.iter().all(|n| now.contains(*n)))
            .collect();
        if next == now {
            return now;
        }
        now = next;
    }
}

/// The first need of `id` that is not in effect: the reason it is greyed out.
pub fn missing_need(id: ModuleId, effect: ModuleSet) -> Option<ModuleId> {
    id.def()
        .needs
        .iter()
        .copied()
        .find(|n| !effect.contains(*n))
}

/// One step of a change: stop or start a module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Step {
    pub id: ModuleId,
    pub on: bool,
}

/// What to do to get from the modules in effect `from` to `to`, in order:
/// first stop what has to stop, whatever needs another module before that one;
/// then start what has to start, a module after what it needs.
pub fn switch_steps(from: ModuleSet, to: ModuleSet) -> Vec<Step> {
    let off = from
        .iter()
        .filter(|id| !to.contains(*id))
        .collect::<Vec<_>>();
    let on = to.iter().filter(|id| !from.contains(*id));
    let stops = off.into_iter().rev().map(|id| Step { id, on: false });
    stops.chain(on.map(|id| Step { id, on: true })).collect()
}

#[cfg(test)]
mod tests;
