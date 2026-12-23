use about_core::agent::{Brief, Mode, Start, Tuning};

use super::ID;
use super::command::complaint;
use super::rules::permission;

fn brief(mode: Mode, guarded: bool) -> Brief {
    Brief {
        session: "ses_1".into(),
        start: Start::New,
        folder: "/mesa".into(),
        reach: vec![std::env::temp_dir()],
        guarded,
        tuning: Tuning {
            agent: ID.into(),
            model: "a/um".into(),
            effort: None,
            mode,
        },
        manner: String::new(),
        inherit: false,
    }
}

#[test]
fn each_mode_asks_for_what_it_says() {
    let edit = |mode| permission(&brief(mode, false))["edit"].clone();
    assert_eq!(edit(Mode::Plan), "deny");
    assert_eq!(edit(Mode::Ask), "ask");
    assert_eq!(edit(Mode::Edit), "allow");
    for mode in [Mode::Plan, Mode::Ask, Mode::Edit] {
        let rules = permission(&brief(mode, false));
        assert_eq!(
            (&rules["*"], &rules["about_*"]),
            (&"ask".into(), &"allow".into())
        );
        assert_eq!(rules["read"]["*.env"], "ask");
    }
    let home = permission(&brief(Mode::Edit, true));
    assert_eq!(
        (&home["read"], &home["grep"]),
        (&"ask".into(), &"ask".into())
    );
}

#[test]
fn the_reason_comes_from_the_log() {
    let line = r#"ERROR 2026-12-23T17:49:13 +2035ms service=llm providerID=x small=false agent=build error={"error":{"name":"AI_APICallError","statusCode":429,"isRetryable":true,"data":{"error":{"message":"Free usage limit reached"}}}} stream error"#;
    assert_eq!(complaint(line).as_deref(), Some("Free usage limit reached"));
    let bare = r#"ERROR t service=llm small=false error={"error":{"name":"AI_APICallError","statusCode":503}} stream error"#;
    assert!(complaint(bare).unwrap().ends_with("503"));
    let many = r#"ERROR t service=llm small=false error={"error":{"name":"AI_RetryError","errors":[{"message":"um"},{"message":"dois"}]}}"#;
    assert_eq!(complaint(many).as_deref(), Some("dois"));
    assert_eq!(complaint(&line.replace("small=false", "small=true")), None);
    let ended = "ERROR t +26ms service=session.processor error=Invalid API key stack=AI_APICallError: Invalid API key";
    assert_eq!(complaint(ended).as_deref(), Some("Invalid API key"));
    assert_eq!(complaint("ERROR t service=lsp quebrou"), None);
}
