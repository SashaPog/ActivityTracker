use super::ModuleId::{Background, Browser, Microphone, Sound, Video};
use super::*;

/// Every combination of choices: 2^8.
fn every_choice() -> impl Iterator<Item = ModuleSet> {
    (0..1u16 << TABLE.len()).map(|bits| {
        TABLE
            .iter()
            .enumerate()
            .filter(|(i, _)| bits >> i & 1 == 1)
            .map(|(_, d)| d.id)
            .collect()
    })
}

#[test]
fn the_table_has_one_row_per_module_and_needs_come_first() {
    for (i, d) in TABLE.iter().enumerate() {
        assert_eq!(d.id as usize, i, "{}", d.key);
        assert_eq!(d.id.def().key, d.key);
        for need in d.needs {
            assert!((*need as usize) < i, "{} needs {need} after itself", d.key);
        }
    }
    let keys: ModuleSet = TABLE.iter().map(|d| d.id).collect();
    assert_eq!(keys, ModuleSet::all());
    assert_eq!(ModuleSet::all().iter().count(), TABLE.len());
}

#[test]
fn every_combination_gives_a_consistent_set() {
    for chosen in every_choice() {
        let effect = in_effect(chosen);
        for id in effect.iter() {
            assert!(chosen.contains(id), "{id} is on but was not chosen");
            for need in id.def().needs {
                assert!(effect.contains(*need), "{id} is on without {need}");
            }
        }
        // As many as possible: a chosen module that is off lacks a need.
        for id in chosen.iter().filter(|id| !effect.contains(*id)) {
            assert!(
                missing_need(id, effect).is_some(),
                "{id} is off for no reason"
            );
        }
        assert_eq!(
            in_effect(effect),
            effect,
            "counting twice changes the result"
        );
    }
}

#[test]
fn choosing_more_never_switches_something_off() {
    for chosen in every_choice() {
        for id in ModuleSet::all().iter() {
            let more = in_effect(chosen.with(id, true));
            assert!(in_effect(chosen).iter().all(|m| more.contains(m)), "{id}");
        }
    }
}

#[test]
fn everything_chosen_is_everything_in_effect() {
    assert_eq!(in_effect(ModuleSet::all()), ModuleSet::all());
    assert_eq!(in_effect(ModuleSet::EMPTY), ModuleSet::EMPTY);
}

#[test]
fn browser_off_stops_video_and_on_again_brings_it_back() {
    let chosen = ModuleSet::all();
    let without = in_effect(chosen.with(Browser, false));
    assert!(!without.contains(Video));
    assert!(without.contains(Sound), "sound only uses the browser");
    assert_eq!(missing_need(Video, without), Some(Browser));
    // The choice for video was never changed.
    assert_eq!(in_effect(chosen), ModuleSet::all());
}

#[test]
fn background_needs_sound_but_not_the_microphone() {
    let chosen = ModuleSet::all();
    let no_sound = in_effect(chosen.with(Sound, false));
    assert!(!no_sound.contains(Background));
    assert!(no_sound.contains(Microphone));
    let no_mic = in_effect(chosen.with(Microphone, false));
    assert!(no_mic.contains(Background) && no_mic.contains(Sound));
}

#[test]
fn a_dependent_module_is_stopped_first_and_started_last() {
    let all = ModuleSet::all();
    let down = switch_steps(all, in_effect(all.with(Sound, false)));
    assert_eq!(
        down,
        [
            Step {
                id: Background,
                on: false
            },
            Step {
                id: Sound,
                on: false
            },
        ]
    );
    let up = switch_steps(in_effect(all.with(Sound, false)), all);
    assert_eq!(
        up,
        [
            Step {
                id: Sound,
                on: true
            },
            Step {
                id: Background,
                on: true
            },
        ]
    );
}

#[test]
fn steps_between_any_two_sets_end_in_the_second() {
    let sets: Vec<ModuleSet> = every_choice().map(in_effect).collect();
    for &from in &sets {
        for &to in &sets {
            let steps = switch_steps(from, to);
            let mut now = from;
            for s in &steps {
                // Never a module on whose need is off, at any point.
                now = now.with(s.id, s.on);
                for id in now.iter() {
                    assert!(missing_need(id, now).is_none(), "{id} without its need");
                }
            }
            assert_eq!(now, to);
        }
    }
    assert_eq!(switch_steps(ModuleSet::all(), ModuleSet::all()), []);
}
