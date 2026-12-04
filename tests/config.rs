use kiwi_keymapper::config::{
    Action, AppAction, AppBehavior, Config, FeedbackPolicy, FeedbackStyle, SpaceTarget,
};

const EXAMPLE: &str = r#"
[hyper]
key = "caps_lock"
tap = "escape"
modifiers = ["command", "control", "option", "shift"]

[bindings]
"hyper+t" = { app = "Ghostty" }
"hyper+s" = { app = "Slack" }
"hyper+a" = { keys = "control+a" }
"left_option+h" = { keys = "left", enabled = false }
"#;

#[test]
fn ui_feedback_defaults_to_errors_and_notification() {
    let compiled = Config::from_toml("").unwrap().compile().unwrap();

    assert_eq!(compiled.ui.feedback, FeedbackPolicy::Errors);
    assert_eq!(compiled.ui.style, FeedbackStyle::Notification);
    assert!(compiled.ui.cheatsheet);
    assert_eq!(compiled.ui.cheatsheet_delay_ms, 1000);
}

#[test]
fn ui_cheatsheet_fields_are_accepted_with_reasonable_delay_bounds() {
    assert!(
        Config::from_toml(
            r#"[ui]
cheatsheet = true
cheatsheet_delay_ms = 5000"#
        )
        .is_ok()
    );

    for delay in [5001, u64::MAX] {
        let parsed = Config::from_toml(&format!(
            "[ui]\ncheatsheet = true\ncheatsheet_delay_ms = {delay}"
        ));
        assert!(parsed.is_ok(), "delay validation belongs to compilation");
        let error = parsed.unwrap().compile().unwrap_err().to_string();
        assert!(error.contains("cheatsheet_delay_ms"), "{error}");
        assert!(error.contains("0..=5000"), "{error}");
    }
}

#[test]
fn compile_precomputes_a_bounded_hyper_binding_summary() {
    let compiled = Config::from_toml(
        r#"
        [bindings]
        "hyper+a" = { app = "Arc" }
        "shift+hyper+t" = { command = "new tab" }
        "left_option+h" = { keys = "left" }
        "hyper+x" = { app = "Disabled", enabled = false }
        "#,
    )
    .unwrap()
    .compile()
    .unwrap();

    let rows = compiled.hyper_binding_summary();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].key, "a");
    assert_eq!(rows[0].kind, "app");
    assert_eq!(rows[0].action, "Arc");
    assert_eq!(rows[1].key, "shift+t");
    assert_eq!(rows[1].kind, "command");

    let long_command = format!("{}\\nignored", "x".repeat(200));
    let truncated = Config::from_toml(&format!(
        r#"
        [ui]
        cheatsheet = true
        [bindings]
        "hyper+a" = {{ command = "{long_command}" }}
        "#
    ))
    .unwrap()
    .compile()
    .unwrap();
    let action = &truncated.hyper_binding_summary()[0].action;
    assert_eq!(action.chars().count(), 160);
    assert!(action.ends_with('…'));
    assert!(!action.chars().any(char::is_control));
}

#[test]
fn cheatsheet_rejects_more_than_64_enabled_hyper_bindings_but_allows_them_when_disabled() {
    let many = many_hyper_bindings(65);
    assert!(many.lines().filter(|line| line.contains("hyper+")).count() > 64);

    let allowed = Config::from_toml(&format!("[ui]\ncheatsheet = false\n[bindings]\n{many}"))
        .unwrap()
        .compile()
        .unwrap();
    assert!(allowed.bindings.len() > 64);

    let error = Config::from_toml(&format!("[ui]\ncheatsheet = true\n[bindings]\n{many}"))
        .unwrap()
        .compile()
        .unwrap_err()
        .to_string();
    assert!(error.contains("cheatsheet"), "{error}");
    assert!(error.contains("64"), "{error}");
    assert!(error.contains("Hyper"), "{error}");

    let at_limit = Config::from_toml(&format!(
        "[ui]\ncheatsheet = true\n[bindings]\n{}",
        many_hyper_bindings(64)
    ))
    .unwrap()
    .compile()
    .unwrap();
    assert_eq!(at_limit.hyper_binding_summary().len(), 64);
}

fn many_hyper_bindings(count: usize) -> String {
    let mut keys = ('a'..='z').map(String::from).collect::<Vec<_>>();
    keys.extend(('0'..='9').map(String::from));
    keys.extend((1..=20).map(|number| format!("f{number}")));
    keys.extend(
        [
            "escape",
            "enter",
            "tab",
            "space",
            "delete",
            "forward_delete",
            "left",
            "right",
            "up",
            "down",
            "home",
            "end",
            "page_up",
            "page_down",
            "minus",
        ]
        .into_iter()
        .map(String::from),
    );
    keys.into_iter()
        .take(count)
        .map(|key| format!("\"hyper+{key}\" = {{ app = \"App{key}\" }}\n"))
        .collect()
}

#[test]
fn partial_and_empty_ui_tables_keep_field_defaults() {
    for contents in [
        "[ui]",
        r#"[ui]
feedback = "all""#,
        r#"[ui]
style = "notification""#,
    ] {
        let compiled = Config::from_toml(contents).unwrap().compile().unwrap();
        let expected_feedback = if contents.contains("feedback") {
            FeedbackPolicy::All
        } else {
            FeedbackPolicy::Errors
        };

        assert_eq!(compiled.ui.feedback, expected_feedback);
        assert_eq!(compiled.ui.style, FeedbackStyle::Notification);
    }
}

#[test]
fn parses_every_supported_ui_feedback_policy() {
    for (value, expected) in [
        ("off", FeedbackPolicy::Off),
        ("errors", FeedbackPolicy::Errors),
        ("all", FeedbackPolicy::All),
    ] {
        let compiled = Config::from_toml(&format!(
            r#"
            [ui]
            feedback = "{value}"
            style = "notification"
            "#
        ))
        .unwrap()
        .compile()
        .unwrap();

        assert_eq!(compiled.ui.feedback, expected);
        assert_eq!(compiled.ui.style, FeedbackStyle::Notification);
    }
}

#[test]
fn rejects_unknown_ui_feedback_and_style_values() {
    for (contents, expected) in [
        (
            r#"[ui]
feedback = "sometimes""#,
            "unknown feedback",
        ),
        (
            r#"[ui]
style = "hud""#,
            "unknown feedback style",
        ),
    ] {
        let error = format!("{:#}", Config::from_toml(contents).unwrap_err());
        assert!(
            error.contains(expected),
            "expected `{expected}` in `{error}`"
        );
    }
}

#[test]
fn parses_portable_hyper_and_binding_actions() {
    let config = Config::from_toml(EXAMPLE).expect("example config should parse");
    let compiled = config.compile().expect("example config should validate");

    assert_eq!(compiled.hyper.key.as_str(), "caps_lock");
    assert_eq!(compiled.hyper.tap.to_string(), "escape");
    assert_eq!(
        compiled.bindings.get("hyper+t"),
        Some(&Action::App(AppAction {
            target: "Ghostty".into(),
            behavior: AppBehavior::Launch,
        }))
    );
    assert_eq!(
        compiled.bindings.get("hyper+a"),
        Some(&Action::SendKeys("control+a".parse().unwrap()))
    );
    assert!(!compiled.bindings.contains_key("left_option+h"));
}

#[test]
fn compiles_app_behaviors_and_defaults_to_launch() {
    let config = Config::from_toml(
        r#"
        [bindings]
        "hyper+l" = { app = "Ghostty" }
        "hyper+h" = { app = "Ghostty", behavior = "hide" }
        "hyper+c" = { app = "Ghostty", behavior = "cycle" }
        "hyper+n" = { app = "Ghostty", behavior = "new_window" }
        "hyper+t" = { app = "Ghostty", behavior = "toggle" }
        "#,
    )
    .unwrap()
    .compile()
    .unwrap();

    for (shortcut, behavior) in [
        ("hyper+l", AppBehavior::Launch),
        ("hyper+h", AppBehavior::Hide),
        ("hyper+c", AppBehavior::Cycle),
        ("hyper+n", AppBehavior::NewWindow),
        ("hyper+t", AppBehavior::Toggle),
    ] {
        assert_eq!(
            config.bindings.get(shortcut),
            Some(&Action::App(AppAction {
                target: "Ghostty".into(),
                behavior,
            }))
        );
    }
}

#[test]
fn compiles_a_sequence_of_url_wait_and_key_steps() {
    let compiled = Config::from_toml(
        r#"
        [bindings]
        "hyper+y" = { sequence = [
          { url = "https://www.youtube.com" },
          { wait_ms = 300 },
          { keys = "slash" },
        ] }
        "#,
    )
    .unwrap()
    .compile()
    .unwrap();

    let (kind, value) = compiled.bindings["hyper+y"].type_and_value();
    assert_eq!(kind, "sequence");
    assert_eq!(
        value,
        "url https://www.youtube.com → wait 300ms → keys slash"
    );
}

#[test]
fn rejects_invalid_sequence_steps() {
    for (sequence, expected) in [
        ("[]", "at least one step"),
        (
            r#"[{ url = "https://example.com", keys = "slash" }]"#,
            "exactly one",
        ),
        ("[{ wait_ms = 5001 }]", "wait_ms"),
        (r#"[{ keys = "hyper+y" }]"#, "virtual `hyper`"),
    ] {
        let config = Config::from_toml(&format!(
            "[bindings]\n\"hyper+y\" = {{ sequence = {sequence} }}"
        ))
        .unwrap();
        let error = config.compile().unwrap_err().to_string();
        assert!(
            error.contains(expected),
            "expected `{expected}` in `{error}"
        );
    }
}

#[test]
fn rejects_behavior_without_app_and_unknown_behavior() {
    for (binding, expected) in [
        (
            r#""hyper+u" = { url = "https://example.com", behavior = "hide" }"#,
            "`behavior` is only valid with `app`",
        ),
        (
            r#""hyper+c" = { command = "echo hi", behavior = "cycle" }"#,
            "`behavior` is only valid with `app`",
        ),
        (
            r#""hyper+k" = { keys = "control+a", behavior = "new_window" }"#,
            "`behavior` is only valid with `app`",
        ),
        (
            r#""hyper+t" = { app = "Ghostty", behavior = "minimize" }"#,
            "unknown app behavior `minimize`; expected `launch`, `toggle`, `hide`, `cycle`, or `new_window`",
        ),
    ] {
        let config = Config::from_toml(&format!("[bindings]\n{binding}\n")).unwrap();
        let error = config.compile().unwrap_err().to_string();
        assert!(
            error.contains(expected),
            "expected `{expected}` in `{error}` for {binding}"
        );
    }
}

#[test]
fn rejects_a_binding_with_more_than_one_action() {
    let config = Config::from_toml(
        r#"
        [bindings]
        "hyper+t" = { app = "Ghostty", keys = "command+t" }
        "#,
    )
    .unwrap();

    let error = config.compile().unwrap_err().to_string();

    assert!(error.contains("hyper+t"));
    assert!(error.contains("exactly one"));
}

#[test]
fn rejects_unknown_keys_with_the_binding_name() {
    let config = Config::from_toml(
        r#"
        [bindings]
        "hyper+definitely_not_a_key" = { app = "Ghostty" }
        "#,
    )
    .unwrap();

    let error = config.compile().unwrap_err().to_string();

    assert!(error.contains("hyper+definitely_not_a_key"));
    assert!(error.contains("unknown key"));
}

#[test]
fn rejects_bindings_that_normalize_to_the_same_chord() {
    let config = Config::from_toml(
        r#"
        [bindings]
        "hyper+shift+a" = { app = "Ghostty" }
        "shift+hyper+a" = { app = "Slack" }
        "#,
    )
    .unwrap();

    let error = config.compile().unwrap_err().to_string();

    assert!(error.contains("duplicate binding"));
    assert!(error.contains("hyper+shift+a"));
}

#[test]
fn rejects_virtual_hyper_in_a_synthetic_keystroke() {
    let config = Config::from_toml(
        r#"
        [bindings]
        "hyper+x" = { keys = "hyper+y" }
        "#,
    )
    .unwrap();

    let error = config.compile().unwrap_err().to_string();

    assert!(error.contains("hyper+x"));
    assert!(error.contains("virtual `hyper`"));
}

#[test]
fn compiles_space_actions_to_mission_control_shortcuts() {
    let compiled = Config::from_toml(
        r#"
        [bindings]
        "hyper+1" = { space = 1 }
        "hyper+9" = { space = 9 }
        "hyper+right" = { space = "next" }
        "hyper+left" = { space = "previous" }
        "hyper+s" = { sequence = [{ space = 2 }, { app = "Slack" }] }
        "#,
    )
    .unwrap()
    .compile()
    .unwrap();

    for (shortcut, target, chord, value) in [
        ("hyper+1", SpaceTarget::Desktop(1), "control+1", "1"),
        ("hyper+9", SpaceTarget::Desktop(9), "control+9", "9"),
        ("hyper+right", SpaceTarget::Next, "control+fn+right", "next"),
        (
            "hyper+left",
            SpaceTarget::Previous,
            "control+fn+left",
            "previous",
        ),
    ] {
        assert_eq!(compiled.bindings[shortcut], Action::Space(target));
        assert_eq!(target.chord(), chord.parse().unwrap());
        assert_eq!(
            compiled.bindings[shortcut].type_and_value(),
            ("space", value.to_string())
        );
    }
    assert_eq!(
        compiled.bindings["hyper+s"].type_and_value().1,
        "space 2 → app Slack"
    );
}

#[test]
fn rejects_invalid_space_actions() {
    for (value, expected) in [
        ("0", "must be in 1..=9"),
        ("10", "must be in 1..=9"),
        ("-1", "must be in 1..=9"),
        (r#""up""#, "unknown space `up`"),
        (r#""next", keys = "a""#, "exactly one"),
        (
            r#""next", behavior = "hide""#,
            "`behavior` is only valid with `app`",
        ),
    ] {
        let config = Config::from_toml(&format!(
            "[bindings]\n\"hyper+x\" = {{ space = {value} }}\n"
        ))
        .unwrap();
        let error = config.compile().unwrap_err().to_string();
        assert!(
            error.contains(expected),
            "expected `{expected}` in `{error}` for {value}"
        );
    }
}
