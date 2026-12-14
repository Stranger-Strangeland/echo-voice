// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/tests/mcp_tidy.rs
// Tests the MCP tidy rule tools against a real app state held in a temporary data folder: who may change
// which rule, and that add, update, move and remove work end to end through `run_tool`.
// Nothing here touches the real data folder or the keychain.

use std::path::PathBuf;
use std::sync::Arc;

use echo_voice_lib::app::state::{lock, new_state, AppState};
use echo_voice_lib::mcp::host::AppToolHost;
use echo_voice_lib::mcp::tools_run::run_tool;
use echo_voice_lib::tidy::builtin::{builtin_rules, BUILTIN_FILLERS, BUILTIN_SPACING};
use echo_voice_lib::tidy::ops;
use echo_voice_lib::tidy::store::load_tidy_rules;
use echo_voice_lib::types::policy::PolicyReport;
use echo_voice_lib::types::settings::Settings;
use echo_voice_lib::types::tidy::{TidyRule, TidySource};
use echo_voice_lib::util::paths::paths_in;
use serde_json::{json, Value};

fn temp_folder(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("echo-voice-mcp-tidy-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    folder
}

/// A host over a fresh state in a temp folder, with the tidy edit switch on or off.
fn host_in(folder: &PathBuf, tidy_edit: bool) -> AppToolHost {
    let mut settings = Settings::default();
    settings.mcp_on = true;
    settings.mcp_tidy_edit = tidy_edit;
    let state: AppState = new_state(paths_in(folder.clone()), None, settings, PolicyReport::default());
    *lock(&state.tidy_rules) = builtin_rules();
    AppToolHost { state: Arc::new(state) }
}

fn run(host: &AppToolHost, name: &str, arguments: Value) -> Value {
    run_tool(host, name, &arguments).unwrap_or_else(|(code, message)| {
        panic!("{name} gave a protocol error {code}: {message}")
    })
}

fn is_error(reply: &Value) -> bool {
    reply["isError"] == true
}

fn error_text(reply: &Value) -> String {
    assert!(is_error(reply), "expected a tool error, got {reply}");
    reply["content"][0]["text"].as_str().unwrap().to_string()
}

/// How many starting rules there are.
fn starting() -> usize {
    builtin_rules().len()
}

fn ids(rules: &[TidyRule]) -> Vec<String> {
    rules.iter().map(|r| r.id.clone()).collect()
}

#[test]
fn the_read_tools_work_with_the_edit_switch_off() {
    let folder = temp_folder("read");
    let host = host_in(&folder, false);

    let list = run(&host, "tidy_rules_list", json!({}));
    assert!(!is_error(&list));
    let rules = list["structuredContent"]["rules"].as_array().unwrap();
    assert_eq!(rules.len(), starting());
    assert_eq!(rules[0]["id"], BUILTIN_FILLERS);
    assert_eq!(rules[0]["source"], "builtIn");

    let preview = run(&host, "tidy_preview", json!({ "text": "so um i think yes" }));
    assert!(!is_error(&preview));
    assert_eq!(preview["structuredContent"]["text"], "So I think yes");
    assert!(preview["structuredContent"]["fired"].as_array().unwrap().len() >= 1);
    // A preview saves and counts nothing.
    assert!(ops::list_rules(&host.state).iter().all(|r| r.hits == 0));
    assert!(!folder.join("tidy-rules.json").exists());

    // A missing or wrong text is a bad argument, not a tool error.
    assert_eq!(run_tool(&host, "tidy_preview", &json!({})).unwrap_err().0, -32602);
    assert_eq!(run_tool(&host, "tidy_preview", &json!({ "text": 5 })).unwrap_err().0, -32602);
}

#[test]
fn the_write_tools_refuse_while_the_switch_is_off() {
    let folder = temp_folder("off");
    let host = host_in(&folder, false);
    let off = "Changing tidy rules over MCP is turned off in Echo Voice's Settings.";
    for (name, arguments) in [
        ("tidy_rule_add", json!({ "kind": "remove", "find": "like" })),
        ("tidy_rule_update", json!({ "id": BUILTIN_FILLERS, "enabled": false })),
        ("tidy_rule_move", json!({ "id": BUILTIN_FILLERS, "toIndex": 2 })),
        ("tidy_rule_remove", json!({ "id": BUILTIN_FILLERS })),
    ] {
        assert_eq!(error_text(&run(&host, name, arguments)), off, "{name}");
    }
    assert_eq!(ops::list_rules(&host.state), builtin_rules());
}

#[test]
fn add_saves_a_rule_made_by_mcp_and_returns_it_as_saved() {
    let folder = temp_folder("add");
    let host = host_in(&folder, true);

    let reply = run(&host, "tidy_rule_add", json!({
        "kind": "remove", "find": "you know, I mean", "note": "Spoken fillers.", "matchCase": false
    }));
    assert!(!is_error(&reply), "{reply}");
    let saved = &reply["structuredContent"];
    assert_eq!(saved["source"], "mcp");
    assert_eq!(saved["kind"], "remove");
    assert_eq!(saved["enabled"], true);
    assert_eq!(saved["wholeWords"], true);
    assert_eq!(saved["hits"], 0);
    assert!(saved["id"].as_str().unwrap().starts_with("r-"));
    assert!(saved["createdUtc"].as_str().unwrap().ends_with('Z'));

    let rules = ops::list_rules(&host.state);
    assert_eq!(rules.len(), starting() + 1);
    assert_eq!(rules[starting()].id, saved["id"].as_str().unwrap());
    assert_eq!(rules[starting()].source, TidySource::Mcp);
    // The table was written to the temp folder.
    assert_eq!(load_tidy_rules(&folder.join("tidy-rules.json")), rules);
    // And it now tidies text.
    let preview = run(&host, "tidy_preview", json!({ "text": "It was, you know, fine" }));
    assert_eq!(preview["structuredContent"]["text"], "It was, fine");
}

#[test]
fn add_with_a_position_puts_the_rule_there() {
    let folder = temp_folder("position");
    let host = host_in(&folder, true);
    let reply = run(&host, "tidy_rule_add", json!({ "kind": "replace", "find": "teh", "replace": "the", "position": 0 }));
    assert!(!is_error(&reply), "{reply}");
    let rules = ops::list_rules(&host.state);
    assert_eq!(rules[0].id, reply["structuredContent"]["id"].as_str().unwrap());
    assert_eq!(rules.len(), starting() + 1);
    // A place past the end means the end.
    let reply = run(&host, "tidy_rule_add", json!({ "kind": "replace", "find": "adn", "replace": "and", "position": 99 }));
    assert!(!is_error(&reply));
    assert_eq!(ops::list_rules(&host.state).last().unwrap().find, "adn");
}

#[test]
fn add_takes_a_spoken_punctuation_rule_with_its_mark() {
    let folder = temp_folder("punctuation");
    let host = host_in(&folder, true);
    let reply = run(&host, "tidy_rule_add", json!({ "kind": "punctuation", "find": "tilde", "replace": "~" }));
    assert!(!is_error(&reply), "{reply}");
    assert_eq!(reply["structuredContent"]["kind"], "punctuation");
    let preview = run(&host, "tidy_preview", json!({ "text": "go home tilde slash docs and a comma here" }));
    assert_eq!(preview["structuredContent"]["text"], "Go home~ slash docs and a, here");
    // No mark and no standard phrase: refused in plain words.
    let text = error_text(&run(&host, "tidy_rule_add", json!({ "kind": "punctuation", "find": "squiggle" })));
    assert!(text.contains("mark"), "{text}");
    // The tool list and the instructions name the kind.
    let listed = echo_voice_lib::mcp::tools_def::tool_list(false, true).to_string();
    assert!(listed.contains("\"punctuation\""));
    assert!(echo_voice_lib::mcp::tools_def::INSTRUCTIONS.contains("punctuation"));
}

#[test]
fn add_takes_a_layout_rule_with_one_of_the_five_actions() {
    let folder = temp_folder("layout");
    let host = host_in(&folder, true);
    let reply = run(&host, "tidy_rule_add", json!({
        "kind": "layout", "find": "dash item, dash entry", "replace": "bullet", "position": 0
    }));
    assert!(!is_error(&reply), "{reply}");
    assert_eq!(reply["structuredContent"]["kind"], "layout");
    assert_eq!(reply["structuredContent"]["replace"], "bullet");
    let preview = run(&host, "tidy_preview", json!({ "text": "dash item tea dash entry coffee" }));
    assert_eq!(preview["structuredContent"]["text"], "- tea\n- coffee");
    // The preview has no fallback field any more.
    assert!(preview["structuredContent"].get("fallbackReason").is_none());
    // An action that is not one of the five is refused in plain words; so is a layout rule with no phrase.
    let text = error_text(&run(&host, "tidy_rule_add", json!({ "kind": "layout", "find": "x y", "replace": "tab" })));
    assert!(text.contains("lineBreak") && text.contains("subBullet"), "{text}");
    assert!(error_text(&run(&host, "tidy_rule_add", json!({ "kind": "layout", "replace": "bullet" }))).contains("phrase"));
    assert_eq!(ops::list_rules(&host.state).len(), starting() + 1);
    // The tool list names layout, and the server's instructions speak of layout commands.
    let listed = echo_voice_lib::mcp::tools_def::tool_list(false, true).to_string();
    assert!(listed.contains("\"layout\"") && listed.contains("subBullet"));
    assert!(echo_voice_lib::mcp::tools_def::INSTRUCTIONS.contains("layout"));
}

#[test]
fn an_emptied_text_comes_back_empty_from_a_preview() {
    let folder = temp_folder("empty");
    let host = host_in(&folder, false);
    let preview = run(&host, "tidy_preview", json!({ "text": "um um um um um um" }));
    assert!(!is_error(&preview), "{preview}");
    assert_eq!(preview["structuredContent"]["text"], "");
}

#[test]
fn add_refuses_bad_rules_with_the_back_ends_words() {
    let folder = temp_folder("refuse");
    let host = host_in(&folder, true);
    // A pattern that does not compile.
    let text = error_text(&run(&host, "tidy_rule_add", json!({ "kind": "pattern", "find": "(" })));
    assert!(!text.is_empty());
    // Nothing to find.
    assert_eq!(
        error_text(&run(&host, "tidy_rule_add", json!({ "kind": "remove", "find": " , " }))),
        "A rule that removes words needs at least one word to remove."
    );
    // Too long.
    let long = "x".repeat(501);
    assert!(error_text(&run(&host, "tidy_rule_add", json!({ "kind": "replace", "find": long }))).contains("500"));
    assert_eq!(ops::list_rules(&host.state).len(), starting());
    // Bad arguments are protocol errors: a fixed kind, a missing kind, a wrong type, an unknown field.
    for arguments in [
        json!({ "kind": "spacing" }),
        json!({ "find": "x" }),
        json!({ "kind": "remove", "find": 5 }),
        json!({ "kind": "remove", "find": "x", "colour": "red" }),
        json!({ "kind": "remove", "find": "x", "position": -1 }),
    ] {
        assert_eq!(run_tool(&host, "tidy_rule_add", &arguments).unwrap_err().0, -32602, "{arguments}");
    }
}

#[test]
fn a_starting_rule_can_be_switched_off_and_on_and_moved_but_not_changed_or_removed() {
    let folder = temp_folder("starting");
    let host = host_in(&folder, true);

    // Switch off and on.
    let reply = run(&host, "tidy_rule_update", json!({ "id": BUILTIN_FILLERS, "enabled": false }));
    assert!(!is_error(&reply), "{reply}");
    assert_eq!(reply["structuredContent"]["enabled"], false);
    assert_eq!(reply["structuredContent"]["source"], "builtIn");
    assert!(!ops::get_rule(&host.state, BUILTIN_FILLERS).unwrap().enabled);
    let reply = run(&host, "tidy_rule_update", json!({ "id": BUILTIN_FILLERS, "enabled": true }));
    assert!(!is_error(&reply));
    assert!(ops::get_rule(&host.state, BUILTIN_FILLERS).unwrap().enabled);

    // Move.
    let reply = run(&host, "tidy_rule_move", json!({ "id": BUILTIN_SPACING, "toIndex": 0 }));
    assert!(!is_error(&reply), "{reply}");
    assert_eq!(ops::list_rules(&host.state)[0].id, BUILTIN_SPACING);
    assert_eq!(reply["structuredContent"]["rules"][0]["id"], BUILTIN_SPACING);

    // Change text or options: refused, with the same words for each field, and nothing changes.
    let before = ops::list_rules(&host.state);
    let refusal = "That is a starting rule. A connected app can switch it on or off and move it, but not change it.";
    for arguments in [
        json!({ "id": BUILTIN_FILLERS, "find": "um" }),
        json!({ "id": BUILTIN_FILLERS, "replace": "x" }),
        json!({ "id": BUILTIN_FILLERS, "note": "mine now" }),
        json!({ "id": BUILTIN_FILLERS, "wholeWords": false }),
        json!({ "id": BUILTIN_FILLERS, "matchCase": true }),
        json!({ "id": BUILTIN_FILLERS, "kind": "replace" }),
        // Even when enabled is given with them.
        json!({ "id": BUILTIN_FILLERS, "enabled": false, "find": "um" }),
    ] {
        assert_eq!(error_text(&run(&host, "tidy_rule_update", arguments.clone())), refusal, "{arguments}");
    }
    assert_eq!(ops::list_rules(&host.state), before);

    // Remove: refused.
    let text = error_text(&run(&host, "tidy_rule_remove", json!({ "id": BUILTIN_FILLERS })));
    assert_eq!(text, "That is a starting rule. A connected app can switch it on or off and move it, but not remove it.");
    assert_eq!(ops::list_rules(&host.state), before);
}

#[test]
fn update_changes_only_the_fields_given_on_a_rule_made_by_mcp_or_the_person() {
    let folder = temp_folder("update");
    let host = host_in(&folder, true);

    let made = run(&host, "tidy_rule_add", json!({
        "kind": "replace", "find": "gonna", "replace": "going to", "note": "Casual speech.", "matchCase": true
    }));
    let id = made["structuredContent"]["id"].as_str().unwrap().to_string();

    let reply = run(&host, "tidy_rule_update", json!({ "id": id, "replace": "going to be", "enabled": false }));
    assert!(!is_error(&reply), "{reply}");
    let saved = &reply["structuredContent"];
    assert_eq!(saved["replace"], "going to be");
    assert_eq!(saved["enabled"], false);
    // What was not given is kept.
    assert_eq!(saved["find"], "gonna");
    assert_eq!(saved["note"], "Casual speech.");
    assert_eq!(saved["matchCase"], true);
    assert_eq!(saved["source"], "mcp");
    assert_eq!(saved["id"], id);

    // A rule the person made may be changed too, and keeps its source.
    let (_, mine) = ops::save_rule(
        &host.state,
        TidyRule { kind: echo_voice_lib::types::tidy::TidyKind::Replace, find: "wanna".into(), replace: "want to".into(), ..TidyRule::default() },
        TidySource::Person,
    )
    .unwrap();
    let reply = run(&host, "tidy_rule_update", json!({ "id": mine.id, "note": "Added by a connected app's edit." }));
    assert!(!is_error(&reply), "{reply}");
    assert_eq!(reply["structuredContent"]["source"], "person");
    assert_eq!(reply["structuredContent"]["find"], "wanna");

    // A refused change is reported and leaves the rule as it was.
    let before = ops::get_rule(&host.state, &id).unwrap();
    let text = error_text(&run(&host, "tidy_rule_update", json!({ "id": id, "kind": "pattern", "find": "(" })));
    assert!(!text.is_empty());
    assert_eq!(ops::get_rule(&host.state, &id).unwrap(), before);

    // Unknown id; missing id; no field.
    assert_eq!(error_text(&run(&host, "tidy_rule_update", json!({ "id": "nope", "note": "x" }))), "There is no rule with that id.");
    assert_eq!(run_tool(&host, "tidy_rule_update", &json!({ "note": "x" })).unwrap_err().0, -32602);
}

#[test]
fn move_changes_the_order_and_refuses_an_unknown_id() {
    let folder = temp_folder("move");
    let host = host_in(&folder, true);
    let a = run(&host, "tidy_rule_add", json!({ "kind": "remove", "find": "like" }))["structuredContent"]["id"]
        .as_str().unwrap().to_string();
    let b = run(&host, "tidy_rule_add", json!({ "kind": "remove", "find": "sort of" }))["structuredContent"]["id"]
        .as_str().unwrap().to_string();

    let reply = run(&host, "tidy_rule_move", json!({ "id": b, "toIndex": 1 }));
    assert!(!is_error(&reply), "{reply}");
    let order = ids(&ops::list_rules(&host.state));
    assert_eq!(order[1], b);
    assert_eq!(order[starting() + 1], a);
    assert_eq!(load_tidy_rules(&folder.join("tidy-rules.json")), ops::list_rules(&host.state));

    assert_eq!(error_text(&run(&host, "tidy_rule_move", json!({ "id": "nope", "toIndex": 0 }))), "There is no rule with that id.");
    assert_eq!(run_tool(&host, "tidy_rule_move", &json!({ "id": a })).unwrap_err().0, -32602);
    assert_eq!(run_tool(&host, "tidy_rule_move", &json!({ "id": a, "toIndex": "top" })).unwrap_err().0, -32602);
}

#[test]
fn remove_deletes_a_rule_made_by_mcp_or_the_person() {
    let folder = temp_folder("remove");
    let host = host_in(&folder, true);
    let mcp_id = run(&host, "tidy_rule_add", json!({ "kind": "remove", "find": "like" }))["structuredContent"]["id"]
        .as_str().unwrap().to_string();
    let (_, mine) = ops::save_rule(
        &host.state,
        TidyRule { find: "teh".into(), replace: "the".into(), ..TidyRule::default() },
        TidySource::Person,
    )
    .unwrap();
    assert_eq!(ops::list_rules(&host.state).len(), starting() + 2);

    let reply = run(&host, "tidy_rule_remove", json!({ "id": mcp_id }));
    assert!(!is_error(&reply), "{reply}");
    assert_eq!(reply["structuredContent"]["removed"], mcp_id);
    assert_eq!(reply["structuredContent"]["rules"].as_array().unwrap().len(), starting() + 1);
    let reply = run(&host, "tidy_rule_remove", json!({ "id": mine.id }));
    assert!(!is_error(&reply), "{reply}");
    assert_eq!(ops::list_rules(&host.state), builtin_rules());
    assert_eq!(load_tidy_rules(&folder.join("tidy-rules.json")), builtin_rules());

    assert_eq!(error_text(&run(&host, "tidy_rule_remove", json!({ "id": mcp_id }))), "There is no rule with that id.");
}

#[test]
fn the_table_stops_at_two_hundred_rules() {
    let folder = temp_folder("full");
    let host = host_in(&folder, true);
    for n in 0..(200 - starting()) {
        let reply = run(&host, "tidy_rule_add", json!({ "kind": "replace", "find": format!("word{n}"), "replace": "x" }));
        assert!(!is_error(&reply), "rule {n}: {reply}");
    }
    assert_eq!(ops::list_rules(&host.state).len(), 200);
    let text = error_text(&run(&host, "tidy_rule_add", json!({ "kind": "remove", "find": "one more" })));
    assert!(text.contains("200"));
}

#[test]
fn switching_the_setting_off_after_the_tools_were_listed_stops_a_write() {
    let folder = temp_folder("late");
    let host = host_in(&folder, true);
    assert!(!is_error(&run(&host, "tidy_rule_add", json!({ "kind": "remove", "find": "like" }))));
    // The person turns the switch off in Settings.
    lock(&host.state.effective).settings.mcp_tidy_edit = false;
    let text = error_text(&run(&host, "tidy_rule_add", json!({ "kind": "remove", "find": "sort of" })));
    assert_eq!(text, "Changing tidy rules over MCP is turned off in Echo Voice's Settings.");
    assert_eq!(ops::list_rules(&host.state).len(), starting() + 1);
}
