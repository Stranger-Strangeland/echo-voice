// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/mcp/tools_def.rs
//! The MCP server's name, instructions, protocol versions and tool definitions.

use serde_json::{json, Value};

/// The server's name as given in `serverInfo`.
pub const SERVER_NAME: &str = "echo-voice";

/// The server's title as given in `serverInfo`.
pub const SERVER_TITLE: &str = "Echo Voice";

/// The instructions sent in the `initialize` reply, word for word.
pub const INSTRUCTIONS: &str = "Echo Voice turns the person's speech into text on their own computer. No tool starts the microphone. To get new dictation, ask the person to press their Echo Voice hotkey and speak, then call wait_for_transcript. Tidy is a short list of rules, applied top to bottom on this computer, that cleans each transcript (filler words, repeated words, spacing, capital letters). Read it with tidy_rules_list and try text on it with tidy_preview, which saves nothing. To improve it over time: preview a transcript, then, only if the person has allowed it, add one small rule with tidy_rule_add and preview again. Prefer plain Remove and Replace rules, and check that a new rule does not change words the person meant. Tidy also acts on spoken layout commands such as \"new line\", \"new paragraph\", \"new bullet\" \"point number\" (say the number after it and the item takes it), \"dot point\" and \"new number\": layout rules turn those phrases into line breaks and list markers, and tidy_rule_add can add more phrases with kind layout. A punctuation rule turns spoken marks (\"comma\", \"full stop\", \"question mark\", \"open bracket\") into the mark; \"dot\" and \"period\" are never turned into a full stop.";

/// The protocol versions this server speaks, newest first.
pub const PROTOCOL_VERSIONS: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

/// Chooses the protocol version: the client's when it is one of ours, else the newest.
pub fn choose_version(asked: Option<&str>) -> String {
    match asked {
        Some(asked) if PROTOCOL_VERSIONS.contains(&asked) => asked.to_string(),
        _ => PROTOCOL_VERSIONS[0].to_string(),
    }
}

/// The schema of a tool with no arguments.
// CHOICE: an empty properties object keeps the schema a plain JSON Schema object.
fn no_args() -> Value {
    json!({ "type": "object", "properties": {}, "additionalProperties": false })
}

/// One tool as `{ name, description, inputSchema }`.
fn tool(name: &str, description: &str, schema: Value) -> Value {
    json!({ "name": name, "description": description, "inputSchema": schema })
}

/// The schema of the rule fields a connected app may give (`tidy_rule_add` and `tidy_rule_update`).
fn tidy_fields() -> Value {
    json!({
        "find": { "type": "string", "description": "What the rule looks for. Remove: the words to take out, separated by commas. Replace: the text to find. Pattern: a regular expression (Rust regex syntax). Repeated words: the words that may repeat. Layout: the spoken phrases, separated by commas. At most 500 characters." },
        "replace": { "type": "string", "description": "What goes in place of the find text (Replace and Pattern only; a Pattern may use $1). For a layout rule, one of lineBreak, paragraph, bullet, numbered, subBullet. For a punctuation rule, the mark to put in (empty: each phrase's standard mark). At most 500 characters." },
        "wholeWords": { "type": "boolean", "description": "Match whole words only (Remove and Replace). Default true." },
        "matchCase": { "type": "boolean", "description": "Capital letters must match. Default false." },
        "note": { "type": "string", "description": "Why the rule exists, in a short plain sentence. At most 300 characters." },
        "enabled": { "type": "boolean", "description": "Whether the rule is applied. Default true." }
    })
}

/// The tools, in order, with `dictionary_add` only when it is allowed and the tidy
/// rule tools that change rules only when `tidy_edit` is true.
pub fn tool_list(dictionary_add: bool, tidy_edit: bool) -> Value {
    let mut tools = vec![
        tool(
            "status",
            "Shows whether Echo Voice is ready, listening or working, the model in use, how long transcripts are kept and how many are held.",
            no_args(),
        ),
        tool(
            "last_transcript",
            "Returns the person's most recent transcript.",
            no_args(),
        ),
        tool(
            "list_transcripts",
            "Lists transcripts still held, newest first, with the first 80 characters of each.",
            json!({
                "type": "object",
                "properties": {
                    "limit": { "type": "integer", "minimum": 1, "maximum": 100, "default": 20 },
                    "since": { "type": "string", "description": "A UTC time such as 2026-12-11T09:30:15Z." }
                },
                "additionalProperties": false
            }),
        ),
        tool(
            "get_transcript",
            "Returns one transcript in full.",
            json!({
                "type": "object",
                "properties": {
                    "id": { "type": "string" }
                },
                "required": ["id"],
                "additionalProperties": false
            }),
        ),
        tool(
            "wait_for_transcript",
            "Waits for the person's next finished transcript and returns it. It does not start the microphone: the person presses their hotkey and speaks.",
            json!({
                "type": "object",
                "properties": {
                    "timeout_seconds": { "type": "integer", "minimum": 1, "maximum": 600, "default": 120 }
                },
                "additionalProperties": false
            }),
        ),
        tool(
            "dictionary_list",
            "Lists the dictionary's words.",
            no_args(),
        ),
        tool(
            "tidy_rules_list",
            "Lists the tidy rules in the order they are applied, top to bottom, each with its id, kind, find and replace text, options, note, who made it (builtIn, person or mcp), how many changes it has made and whether it is on.",
            no_args(),
        ),
        tool(
            "tidy_preview",
            "Applies the tidy rules as they are now to a text and returns the tidied text, which rules changed it (id and number of changes). The tidied text may be empty (a transcript of only filler words) and may contain line breaks and list markers. Nothing is saved or counted. Use it before and after changing a rule.",
            json!({
                "type": "object",
                "properties": {
                    "text": { "type": "string", "description": "The text to tidy, such as a transcript's original text." }
                },
                "required": ["text"],
                "additionalProperties": false
            }),
        ),
    ];
    if dictionary_add {
        tools.push(tool(
            "dictionary_add",
            "Adds a word to the person's dictionary.",
            json!({
                "type": "object",
                "properties": {
                    "word": { "type": "string" },
                    "heard_as": { "type": "string" }
                },
                "required": ["word"],
                "additionalProperties": false
            }),
        ));
    }
    if tidy_edit {
        let mut add_props = tidy_fields();
        add_props["kind"] = json!({
            "type": "string",
            "enum": ["remove", "replace", "pattern", "repeatedWords", "layout", "punctuation"],
            "description": "What the rule does. See the tool description."
        });
        add_props["position"] = json!({
            "type": "integer",
            "minimum": 0,
            "description": "Where to put the rule in the table; 0 is the top. Left out, the rule goes at the end."
        });
        let mut update_props = tidy_fields();
        update_props["id"] = json!({ "type": "string", "description": "The id of the rule, from tidy_rules_list." });
        update_props["kind"] = json!({
            "type": "string",
            "enum": ["remove", "replace", "pattern", "repeatedWords", "layout", "punctuation"],
            "description": "Change what the rule does. Not for starting rules."
        });
        tools.push(tool(
            "tidy_rule_add",
            "Adds a tidy rule of your own to the person's table. The kinds are: remove (takes out each word or phrase in find, separated by commas, and the commas left behind, for example \"you know, I mean\"); replace (swaps the plain text in find for replace); pattern (find is a regular expression in Rust regex syntax and replace may use $1; use it only when remove and replace cannot do the job; a pattern that does not compile is refused); repeatedWords (keeps one of a word said twice in a row, such as \"the the\"; find lists words that may repeat, such as \"had, that, is\"). layout (spoken layout commands: find lists the phrases that are said, separated by commas, such as \"new bullet, next bullet\"; replace is exactly one action: lineBreak, paragraph, bullet (a new line starting \"- \"), numbered (a new line \"1. \", \"2. \", counting on), subBullet (a new line indented four spaces, \"    - \"), saidNumber (find lists number words; one said alone at the start of a sentence, then a pause, starts that numbered item) or joinPauses (find is \"..., …\"; takes out the dots written for a pause); whole phrases only, capital letters ignored; the phrase and the comma or full stop Whisper put around it are removed; a layout rule acts wherever the phrase is said, so choose phrases that are rarely said otherwise). punctuation (spoken marks: find lists the phrases said, such as \"tilde\"; replace is the mark to put in, such as \"~\"; leave replace empty only for the standard phrases comma, full stop, question mark, exclamation mark, colon, semicolon, open bracket, close bracket, open quote, close quote and ellipsis; the mark attaches to the word before it, opening brackets and quotes to the word after, and the commas and full stops Whisper wrote around the phrase are removed; \"dot\" and \"period\" are not standard phrases). The two fixed starting rules, spacing and capital letters, cannot be added. Whole words and match case are options for remove and replace. Rules apply top to bottom, so put a rule above any rule it should run before. The table holds 200 rules at most. Preview with tidy_preview first. Returns the rule as saved, with its id.",
            json!({
                "type": "object",
                "properties": add_props,
                "required": ["kind"],
                "additionalProperties": false
            }),
        ));
        tools.push(tool(
            "tidy_rule_update",
            "Changes the fields you give of one tidy rule and leaves the rest as they are. You may change a rule made by the person or by a connected app. A starting rule (made by builtIn) can only be switched on or off with enabled. Returns the rule as saved.",
            json!({
                "type": "object",
                "properties": update_props,
                "required": ["id"],
                "additionalProperties": false
            }),
        ));
        tools.push(tool(
            "tidy_rule_move",
            "Moves a tidy rule to a place in the table; 0 is the top. Any rule may be moved, starting rules included. Returns the whole table in its new order.",
            json!({
                "type": "object",
                "properties": {
                    "id": { "type": "string" },
                    "toIndex": { "type": "integer", "minimum": 0, "description": "The new place; 0 is the top. A place past the end means the end." }
                },
                "required": ["id", "toIndex"],
                "additionalProperties": false
            }),
        ));
        tools.push(tool(
            "tidy_rule_remove",
            "Removes a tidy rule made by the person or by a connected app. A starting rule cannot be removed: switch it off with tidy_rule_update instead. Returns the whole table.",
            json!({
                "type": "object",
                "properties": {
                    "id": { "type": "string" }
                },
                "required": ["id"],
                "additionalProperties": false
            }),
        ));
    }
    json!({ "tools": tools })
}

/// The names of the tools `tool_list` would give, in the same order.
pub fn tool_names(dictionary_add: bool, tidy_edit: bool) -> Vec<&'static str> {
    let mut names = vec![
        "status",
        "last_transcript",
        "list_transcripts",
        "get_transcript",
        "wait_for_transcript",
        "dictionary_list",
        "tidy_rules_list",
        "tidy_preview",
    ];
    if dictionary_add {
        names.push("dictionary_add");
    }
    if tidy_edit {
        names.extend(["tidy_rule_add", "tidy_rule_update", "tidy_rule_move", "tidy_rule_remove"]);
    }
    names
}
