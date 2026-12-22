//! What the switches of the Sound and Microphone modules do to the time that
//! counts (task R.15.3): a source that is off sets no bit, so what it alone
//! kept alive turns AFK, and what another module keeps alive stays.

use tracker_base::modules::in_effect;

use super::*;

/// The modules with Sound and Microphone as given, the rest on.
fn with(sound: bool, mic: bool) -> ModuleSet {
    ModuleSet::all()
        .with(ModuleId::Sound, sound)
        .with(ModuleId::Microphone, mic)
}

/// An app with sound and an open microphone, and 200 s without input.
fn call_in_a_player(modules: ModuleSet) -> Vec<(i64, i64, String, u8)> {
    let mut h = Harness::new();
    h.modules = modules;
    let w = window("vlc.exe", "x");
    (h.audio, h.mic) = (true, true);
    h.ticks(20, Some(&w), true); // last input at 19 s
    h.ticks(200, Some(&w), false);
    h.states()
}

#[test]
fn sound_and_microphone_each_keep_time_passive_alone() {
    let (audio, mic) = (PassiveReason::AUDIO.0, PassiveReason::MIC.0);
    for (modules, reasons) in [
        (with(true, true), audio | mic),
        (with(true, false), audio),
        (with(false, true), mic),
    ] {
        assert_eq!(
            call_in_a_player(modules),
            [st(0, 19, "active", 0), st(19, 220, "passive", reasons)],
            "{modules:?}"
        );
    }
}

#[test]
fn with_sound_and_microphone_off_a_call_in_a_player_is_afk() {
    assert_eq!(
        call_in_a_player(with(false, false)),
        [st(0, 19, "active", 0), st(19, 220, "afk", 0)]
    );
}

/// The front tab reports sound, and nothing else keeps the time alive.
fn tab_with_sound(modules: ModuleSet) -> Vec<(i64, i64, String, u8)> {
    let mut h = Harness::with_modules();
    h.modules = modules;
    h.hello();
    h.browser(BrowserEventKind::Message(ExtMessage::Tab {
        ts: 0,
        window_id: 1,
        tab_id: 1,
        url: "https://music.example/".into(),
        title: "Song".into(),
        audible: true,
        genre: None,
    }));
    let w = chrome("Song");
    h.ticks(20, Some(&w), true);
    h.ticks(400, Some(&w), false); // browsers are AFK after 300 s
    h.states()
}

#[test]
fn the_sound_of_a_tab_counts_only_while_sound_is_on() {
    let on = tab_with_sound(with(true, true));
    assert_eq!(on.last().map(|s| s.2.as_str()), Some("passive"), "{on:?}");
    // The microphone has nothing to do with it.
    let no_mic = tab_with_sound(with(true, false));
    assert_eq!(no_mic, on);
    let off = tab_with_sound(with(false, true));
    assert_eq!(off.last().map(|s| s.2.as_str()), Some("afk"), "{off:?}");
}

#[test]
fn switching_sound_off_does_not_rewrite_what_was_recorded() {
    let mut h = Harness::new();
    let w = window("vlc.exe", "x");
    h.audio = true;
    h.ticks(20, Some(&w), true);
    h.ticks(100, Some(&w), false); // passive so far
    h.modules = with(false, true);
    h.ticks(200, Some(&w), false);
    let states = h.states();
    // The 100 s heard stay passive; only what came after is judged without it.
    assert_eq!(states.first(), Some(&st(0, 19, "active", 0)));
    assert!(
        states.iter().any(|s| s.2 == "passive" && s.0 == 19),
        "{states:?}"
    );
}

/// A video plays in the tab in front, nothing else is going on.
fn silent_video(modules: ModuleSet) -> (Vec<(i64, i64, String, u8)>, usize) {
    let mut h = Harness::with_modules();
    h.modules = modules;
    h.hello();
    h.tab("https://film.example/", "Film");
    h.browser(BrowserEventKind::Message(ExtMessage::Video {
        playing: true,
    }));
    let w = chrome("Film");
    h.ticks(20, Some(&w), true);
    h.ticks(400, Some(&w), false);
    let sites = h.web_rows().iter().filter(|r| r.2.is_some()).count();
    (h.states(), sites)
}

fn last_state(states: &[(i64, i64, String, u8)]) -> &str {
    states.last().map_or("", |s| s.2.as_str())
}

#[test]
fn a_video_keeps_time_passive_only_while_video_is_on() {
    let (on, _) = silent_video(ModuleSet::all());
    assert_eq!(last_state(&on), "passive", "{on:?}");
    let (off, _) = silent_video(ModuleSet::all().with(ModuleId::Video, false));
    assert_eq!(last_state(&off), "afk", "{off:?}");
}

#[test]
fn browser_off_stops_video_too_and_the_site_is_not_recorded() {
    let (on, sites_on) = silent_video(ModuleSet::all());
    assert_eq!(last_state(&on), "passive");
    assert!(sites_on > 0, "the site is recorded with the browser module");
    // The set in effect: Video needs the Browser.
    let modules = in_effect(ModuleSet::all().with(ModuleId::Browser, false));
    let (off, sites_off) = silent_video(modules);
    assert_eq!(last_state(&off), "afk", "{off:?}");
    assert_eq!(sites_off, 0, "no site, no title, no url");
    // On again: both are back.
    let (back, sites_back) = silent_video(in_effect(ModuleSet::all()));
    assert_eq!(last_state(&back), "passive");
    assert!(sites_back > 0);
}
