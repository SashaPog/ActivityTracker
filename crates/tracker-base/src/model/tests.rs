use std::sync::Arc;

use super::*;
use crate::browsers::BROWSERS;
use crate::modules::ModuleSet;

const T0: i64 = 1_765_000_000_000;

fn active_key(app: i64) -> SampleKey {
    SampleKey {
        layer: Layer::Main,
        state: State::Active,
        app_id: Some(AppId(app)),
        title_id: Some(TitleId(1)),
        url_id: None,
        site_id: None,
        alias_id: None,
        kept_id: None,
        addr_hash: None,
        private: false,
        away_reason: None,
    }
}

#[test]
fn fake_clock_advances_deterministically() {
    let c = FakeClock::new(T0);
    assert_eq!((c.now_ms(), c.mono_ms()), (T0, 0));
    c.advance(1000);
    c.advance(500);
    assert_eq!((c.now_ms(), c.mono_ms()), (T0 + 1500, 1500));
}

#[test]
fn fake_clock_wall_jump_leaves_monotonic_alone() {
    let c = FakeClock::new(T0);
    c.advance(1000);
    c.jump_wall(-3_600_000);
    assert_eq!(c.now_ms(), T0 + 1000 - 3_600_000);
    assert_eq!(c.mono_ms(), 1000);
}

#[test]
fn fake_clock_is_usable_as_dyn_clock_across_threads() {
    let c = std::sync::Arc::new(FakeClock::new(T0));
    let dyn_c: std::sync::Arc<dyn Clock> = c.clone();
    std::thread::spawn(move || c.advance(42))
        .join()
        .expect("thread");
    assert_eq!(dyn_c.mono_ms(), 42);
}

#[test]
fn system_clock_is_monotonic_and_plausible() {
    let c = SystemClock::new();
    let a = c.mono_ms();
    let b = c.mono_ms();
    assert!(b >= a);
    assert!(c.now_ms() > T0 - 365 * 86_400_000);
}

#[test]
fn db_enums_round_trip() {
    for s in State::ALL {
        assert_eq!(State::parse(s.as_str()).expect("state"), *s);
    }
    for l in Layer::ALL {
        assert_eq!(Layer::parse(l.as_str()).expect("layer"), *l);
    }
    for r in AwayReason::ALL {
        assert_eq!(AwayReason::parse(r.as_str()).expect("reason"), *r);
    }
    for k in AppKind::ALL {
        assert_eq!(AppKind::parse(k.as_str()).expect("kind"), *k);
    }
    assert!(State::parse("idle").is_err());
    assert_eq!(Layer::BgWatch.as_str(), "bg_watch");
}

#[test]
fn browsers_come_from_the_exe_list() {
    for exe in BROWSERS.iter().map(|b| b.exe) {
        assert_eq!(AppKind::detect(exe, None), AppKind::Browser, "{exe}");
    }
    assert_eq!(AppKind::detect("code.exe", None), AppKind::App);
    assert_eq!(AppKind::detect("firefox.exe", None), AppKind::App);
    // The lists are lowercase and callers pass lowercase names.
    for list in [
        GAME_EXES,
        GAME_DIRS,
        NON_GAME_DIRS,
        NON_GAME_EXES,
        MUSIC_EXES,
        MUSIC_HOSTS,
    ] {
        assert!(list.iter().all(|e| *e == e.to_lowercase()));
    }
}

#[test]
fn music_players_on_the_web_are_known_by_their_host() {
    assert!(is_music_url("https://music.youtube.com/watch?v=a"));
    assert!(is_music_url("https://open.spotify.com"));
    assert!(!is_music_url("https://www.youtube.com/watch?v=a"));
    assert!(!is_music_url("https://example.com/music.youtube.com/"));
    assert!(!is_music_url("music.youtube.com"));
}

#[test]
fn known_tools_in_library_folders_stay_apps() {
    let steam = r"E:\SteamLibrary\steamapps\common";
    for (exe, path) in [
        (
            "wallpaper64.exe",
            format!(r"{steam}\wallpaper_engine\wallpaper64.exe"),
        ),
        (
            "ui32.exe",
            format!(r"{steam}\wallpaper_engine\bin\ui32.exe"),
        ),
        (
            "vrmonitor.exe",
            format!(r"{steam}\SteamVR\bin\win64\vrmonitor.exe"),
        ),
        ("soundpad.exe", format!(r"{steam}\Soundpad\Soundpad.exe")),
        (
            "losslessscaling.exe",
            format!(r"{steam}\Lossless Scaling\LosslessScaling.exe"),
        ),
        (
            "vc_redist.x64.exe",
            format!(r"{steam}\Game\_CommonRedist\vcredist\vc_redist.x64.exe"),
        ),
        // A known tool exe in an unexpected folder.
        ("soundpad.exe", format!(r"{steam}\Sound Pad\soundpad.exe")),
    ] {
        assert!(AppKind::is_known_tool(exe, Some(&path)), "{path}");
        assert_eq!(AppKind::detect(exe, Some(&path)), AppKind::App, "{path}");
    }
    // Games next to them are still games.
    let game = format!(r"{steam}\SteamVRGame\game.exe");
    assert_eq!(AppKind::detect("game.exe", Some(&game)), AppKind::Game);
    assert!(!AppKind::is_known_tool("game.exe", Some(&game)));
}

#[test]
fn games_come_from_the_exe_list_and_library_folders() {
    assert_eq!(AppKind::detect("aion2.exe", None), AppKind::Game);
    let detect = |path: &str| AppKind::detect("x.exe", Some(path));
    for path in [
        r"E:\SteamLibrary\steamapps\common\AION2\Aion2\Binaries\Win64\AION2.exe",
        r"C:\Program Files (x86)\Steam\steamapps\common\Game\game.exe",
        r"D:\Epic Games\Fortnite\FortniteClient-Win64-Shipping.exe",
        r"C:\GOG Games\Witcher 3\bin\x64\witcher3.exe",
        r"C:\Program Files (x86)\GOG Galaxy\Games\Cyberpunk 2077\bin\x64\Cyberpunk2077.exe",
        r"C:\Riot Games\VALORANT\live\VALORANT.exe",
        r"C:\XboxGames\Starfield\Content\Starfield.exe",
        "c:/program files/ea games/game/game.exe",
    ] {
        assert_eq!(detect(path), AppKind::Game, "{path}");
    }
    for path in [
        r"C:\Program Files (x86)\Steam\steam.exe",
        r"C:\Program Files (x86)\Epic Games\Launcher\Portal\Binaries\Win64\EpicGamesLauncher.exe",
        r"C:\Riot Games\Riot Client\RiotClientServices.exe",
        r"C:\Program Files (x86)\GOG Galaxy\GalaxyClient.exe",
        r"C:\Program Files\JetBrains\RustRover\bin\rustrover64.exe",
    ] {
        assert_eq!(detect(path), AppKind::App, "{path}");
    }
    // The browser list wins over a library folder.
    assert_eq!(
        AppKind::detect("chrome.exe", Some(r"C:\Riot Games\chrome.exe")),
        AppKind::Browser
    );
}

#[test]
fn passive_reason_bits_match_schema() {
    let r = PassiveReason::AUDIO | PassiveReason::MIC;
    assert_eq!(r.0, 5);
    assert!(r.contains(PassiveReason::AUDIO));
    assert!(!r.contains(PassiveReason::FULLSCREEN));
    assert!(PassiveReason::NONE.is_empty());
}

#[test]
fn sample_keys_differ_on_any_field() {
    let a = active_key(1);
    assert_eq!(a, active_key(1));
    assert_ne!(a, active_key(2));
    assert_ne!(
        a,
        SampleKey {
            state: State::Afk,
            ..a
        }
    );
    assert_eq!(SampleKey::away(AwayReason::Lock).app_id, None);
}

#[test]
fn segment_rejects_negative_duration() {
    let s = Segment::new(T0, T0 + HEARTBEAT_MS, active_key(1)).expect("valid");
    assert_eq!((s.start_ms, s.end_ms), (T0, T0 + 1000));
    assert!(Segment::new(T0, T0 - 1, active_key(1)).is_err());
    assert!(Segment::new(T0, T0, active_key(1)).is_ok());
}

#[test]
fn heartbeat_input_ms_takes_latest_of_keyboard_and_gamepad() {
    let mut hb = Heartbeat {
        ts_ms: T0,
        mono_ms: 0,
        window: None,
        last_input_ms: T0 - 5000,
        last_gamepad_ms: None,
        last_synthetic_ms: None,
        signals: PassiveReason::NONE,
        modules: ModuleSet::all(),
        audible_others: Arc::default(),
    };
    assert_eq!(hb.input_ms(), T0 - 5000);
    hb.last_gamepad_ms = Some(T0 - 1000);
    assert_eq!(hb.input_ms(), T0 - 1000);
    hb.last_gamepad_ms = Some(T0 - 9000);
    assert_eq!(hb.input_ms(), T0 - 5000);
}

#[test]
fn recent_synthetic_is_within_the_last_minute() {
    let mut hb = Heartbeat {
        ts_ms: 100_000,
        mono_ms: 0,
        window: None,
        last_input_ms: 0,
        last_gamepad_ms: None,
        last_synthetic_ms: None,
        signals: PassiveReason::NONE,
        modules: ModuleSet::all(),
        audible_others: Arc::default(),
    };
    let mut age = |last_synthetic_ms| {
        hb.last_synthetic_ms = last_synthetic_ms;
        hb.recent_synthetic_age()
    };
    assert_eq!(age(None), None);
    assert_eq!(age(Some(100_000)), Some(0));
    assert_eq!(age(Some(40_000)), Some(60_000));
    assert_eq!(age(Some(39_999)), None);
    assert_eq!(age(Some(100_500)), None, "future");
}
