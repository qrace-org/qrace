// This code is part of qrace.
//
// (C) Copyright Chalmers Next Labs AB 2027
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

//! What an editor is told of a program, over the protocol.

use std::path::Path;

use qrace::{QuantumCircuit, SvgOptions, Theme, draw_svg};
use qrace_language_server::Server;
use serde_json::{Value, json};

const URI: &str = "file:///bell.qasm";
const BELL: &str = "\
OPENQASM 3.0;
include \"stdgates.inc\";

gate bell a, b {
    h a;
    cx a, b;
}

qubit[2] q;
bit[2] c;
bell q[0], q[1];
c = measure q;
";

/// An editor with one program open, and what the server says is wrong with it.
struct Editor {
    server: Server,
    mistakes: Vec<String>,
}

impl Editor {
    fn open(text: &str) -> Self {
        let mut editor = Self {
            server: Server::default(),
            mistakes: Vec::new(),
        };
        let document = json!({"uri": URI, "languageId": "openqasm", "version": 1, "text": text});
        editor.notify("textDocument/didOpen", json!({"textDocument": document}));
        editor
    }

    fn change(&mut self, text: &str) {
        let params = json!({
            "textDocument": {"uri": URI, "version": 2},
            "contentChanges": [{"text": text}],
        });
        self.notify("textDocument/didChange", params);
    }

    /// Tells the server something, and keeps the mistakes it finds as `line:start-end: message`.
    fn notify(&mut self, method: &str, params: Value) {
        let message = json!({"jsonrpc": "2.0", "method": method, "params": params});
        let answers = self.server.receive(&message.to_string());
        let answer: Value = serde_json::from_str(&answers[0]).unwrap();
        assert_eq!(answer["method"], "textDocument/publishDiagnostics");
        assert_eq!(answer["params"]["uri"], URI);

        self.mistakes.clear();
        for diagnostic in answer["params"]["diagnostics"].as_array().unwrap() {
            let (start, end) = (&diagnostic["range"]["start"], &diagnostic["range"]["end"]);
            self.mistakes.push(format!(
                "{}:{}-{}: {}",
                start["line"],
                start["character"],
                end["character"],
                diagnostic["message"].as_str().unwrap(),
            ));
        }
    }

    /// Asks something about a place, given by its line and character, both from 0.
    fn ask(&mut self, method: &str, (line, character): (u32, u32), more: Value) -> Value {
        let mut params = json!({
            "textDocument": {"uri": URI},
            "position": {"line": line, "character": character},
        });
        for (key, value) in more.as_object().unwrap() {
            params[key] = value.clone();
        }
        request(&mut self.server, method, params)
    }

    fn get_completions(&mut self, place: (u32, u32)) -> Vec<String> {
        let answer = self.ask("textDocument/completion", place, json!({}));
        let items = answer["result"].as_array().unwrap();
        items
            .iter()
            .map(|item| item["label"].as_str().unwrap().to_owned())
            .collect()
    }

    fn get_hover(&mut self, place: (u32, u32)) -> Value {
        let answer = self.ask("textDocument/hover", place, json!({}));
        answer["result"]["contents"]["value"].clone()
    }
}

impl Editor {
    /// The answer to `qrace/draw`, with its `svg` or its `reason`.
    fn draw(&mut self, options: Value) -> Value {
        let mut params = options;
        params["textDocument"] = json!({"uri": URI});
        request(&mut self.server, "qrace/draw", params)
    }

    fn get_reason(&mut self) -> String {
        let answer = self.draw(json!({}));
        assert!(answer["result"]["svg"].is_null(), "{answer}");
        answer["result"]["reason"].as_str().unwrap().to_owned()
    }
}

fn request(server: &mut Server, method: &str, params: Value) -> Value {
    let message = json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params});
    let answers = server.receive(&message.to_string());
    assert_eq!(answers.len(), 1);
    serde_json::from_str(&answers[0]).unwrap()
}

#[test]
fn a_program_without_a_mistake_has_none_reported() {
    assert!(Editor::open(BELL).mistakes.is_empty());
}

#[test]
fn every_wrong_name_is_reported_where_it_is() {
    let editor = Editor::open(
        "qubit[2] q;\nbit q;\nint n = m + 1;\nhadamard q[0];\ncx q[0];\nrx(twice(pi)) q[0];\n",
    );

    assert_eq!(
        editor.mistakes,
        [
            "1:4-5: 'q' is declared already",
            "2:8-9: there is no variable named 'm'",
            "3:0-8: there is no gate named 'hadamard'",
            "4:0-2: the gate 'cx' takes 0 angles and 2 qubits, and is given 0 and 1",
            "5:3-8: there is no function named 'twice'",
        ]
    );
}

#[test]
fn several_mistakes_are_reported_at_once() {
    let text = "qubit[2] q;\nx q[5];\ncx q[0], q[0];\nh q[0;\nhadamard q[0];\nbit c = ;\n";
    let mut editor = Editor::open(text);

    assert_eq!(
        editor.mistakes,
        [
            "3:5-6: expected ']', found ';'",
            "5:8-9: expected an expression, found ';'",
            "4:0-8: there is no gate named 'hadamard'",
            "1:2-3: 'q' has 2 members, and none at 5",
            "2:0-2: the gate 'cx' is on 'q[0]' twice",
        ]
    );

    editor.change("qubit[2] q;\nh q[0];\n");
    assert!(editor.mistakes.is_empty());
}

#[test]
fn a_finished_line_is_not_wrong_for_a_half_typed_one() {
    for text in [
        "qubit[2] q;\nint i = 5;\ni = 0\nx q[i];\n",
        "int d = 0;\nd = ;\nint e = 4 / d;\n",
        "def f() -> int { return 1 +; }\nint a = f();\n",
        "qubit[2] q;\nint i = 5;\nif (true) { int i = ; x q[i]; }\n",
    ] {
        let editor = Editor::open(text);

        assert_eq!(editor.mistakes.len(), 1, "{text}: {:?}", editor.mistakes);
    }
}

#[test]
fn what_a_half_typed_line_declares_is_not_reported_as_missing() {
    for text in [
        "qubit[2 q;\nh q[0];\nbit c = measure q[1];\n",
        "include \"own.inc\"\nqubit q;\nown q;\n",
        "gate pair a, b {\nqubit[2] q;\npair q[0], q[1];\n",
    ] {
        let editor = Editor::open(text);

        assert_eq!(editor.mistakes.len(), 1, "{text}: {:?}", editor.mistakes);
    }
}

#[test]
fn a_name_is_known_from_its_declaration_to_the_end_of_its_block() {
    for (text, mistake) in [
        ("qubit q; for int i in [0:1] { rx(i) q; }", None),
        (
            "qubit q; for int i in [0:1] { } rx(i) q;",
            Some("variable named 'i'"),
        ),
        ("int i = 1; if (i == 1) { int i = 2; }", None),
        (
            "def f(int a) -> int { if (a == 0) { return 0; } return f(a - 1); } int i = f(1);",
            None,
        ),
        ("qubit q; g q; gate g a { }", Some("gate named 'g'")),
        ("qubit q; ctrl @ x $0, q; ctrl(2) @ x $0, $1, q;", None),
        ("include \"mine.inc\"; qubit q; g q;", None),
    ] {
        let mistakes = Editor::open(text).mistakes;

        match mistake {
            Some(name) => assert!(mistakes[0].ends_with(name), "{text}: {mistakes:?}"),
            None => assert!(mistakes.is_empty(), "{text}: {mistakes:?}"),
        }
    }
}

#[test]
fn a_calibration_may_use_what_the_chip_declares() {
    let editor = Editor::open(
        "defcalgrammar \"openpulse\";\n\
         cal { waveform w = gaussian(1.0, 100ns, 20ns); }\n\
         defcal flip $0 { play(q0_drive, w); }\n\
         flip $0;\n\
         rx(w) $0;\n",
    );

    assert_eq!(editor.mistakes, ["4:3-4: there is no variable named 'w'"]);
}

#[test]
fn an_openqasm_2_program_is_read() {
    let program = "OPENQASM 2.0;\ninclude \"qelib1.inc\";\nqreg q[1];\nh q[0];\n";

    assert!(Editor::open(program).mistakes.is_empty());
    assert_eq!(Editor::open(&program.replace("];", ";")).mistakes.len(), 1);
}

#[test]
fn the_examples_of_qrace_have_no_mistake() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../examples");
    let mut count = 0;
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path
            .extension()
            .is_some_and(|extension| extension == "qasm")
        {
            let text = std::fs::read_to_string(&path).unwrap();
            assert_eq!(Editor::open(&text).mistakes, [""; 0], "{}", path.display());
            count += 1;
        }
    }
    assert!(count > 0);
}

#[test]
fn a_word_is_finished_with_what_the_program_and_the_language_have() {
    let mut editor = Editor::open(BELL);

    let words = editor.get_completions((10, 0));

    for word in ["bell", "q", "c", "cx", "measure", "pi", "sin", "qubit"] {
        assert!(words.contains(&word.to_owned()), "{word}");
    }
    assert!(!words.contains(&"newframe".to_owned()));
}

#[test]
fn the_names_are_still_offered_while_a_line_is_half_typed() {
    let mut editor = Editor::open(BELL);

    editor.change(&format!("{BELL}be"));

    assert!(editor.get_completions((12, 2)).contains(&"bell".to_owned()));
}

#[test]
fn the_names_before_a_half_typed_line_are_offered_in_a_program_that_never_parsed() {
    let mut editor = Editor::open("qubit[2] pair;\ncx pai\nh pair[0];\n");

    assert!(editor.get_completions((1, 6)).contains(&"pair".to_owned()));
}

#[test]
fn nothing_is_offered_in_a_comment() {
    let mut editor = Editor::open("qubit q; // the q");

    assert!(editor.get_completions((0, 17)).is_empty());
}

#[test]
fn a_name_is_shown_as_it_is_declared() {
    let mut editor = Editor::open(BELL);

    assert_eq!(
        editor.get_hover((10, 1)),
        "```openqasm\ngate bell a, b\n```"
    );
    assert_eq!(editor.get_hover((10, 5)), "```openqasm\nqubit[2] q\n```");
    assert_eq!(
        editor.get_hover((5, 5)),
        "```openqasm\ngate cx c, t\n```\n\nApplies `x` to `t` where `c` is 1"
    );
    assert_eq!(editor.get_hover((2, 0)), Value::Null);
}

#[test]
fn a_gate_is_not_shown_as_a_variable_of_its_name() {
    let mut editor = Editor::open("qubit q;\nh q;\nif (true) { int h = 1; }\n");

    let shown = editor.get_hover((1, 0));

    assert!(shown.as_str().unwrap().contains("gate h"), "{shown}");
}

#[test]
fn a_name_in_a_half_typed_line_is_known() {
    let mut editor = Editor::open("qubit pair;\nh pair\n");

    assert_eq!(editor.get_hover((1, 3)), "```openqasm\nqubit pair\n```");
    let definition = editor.ask("textDocument/definition", (1, 3), json!({}));
    assert_eq!(definition["result"]["range"]["start"]["line"], 0);
}

#[test]
fn a_name_is_found_where_it_is_declared_and_where_it_is_used() {
    let mut editor = Editor::open(BELL);

    let definition = editor.ask("textDocument/definition", (11, 12), json!({}));
    assert_eq!(
        definition["result"],
        json!({"uri": URI, "range": {
            "start": {"line": 8, "character": 9},
            "end": {"line": 8, "character": 10},
        }})
    );

    let context = json!({"context": {"includeDeclaration": true}});
    let references = editor.ask("textDocument/references", (8, 9), context);
    let lines: Vec<&Value> = references["result"]
        .as_array()
        .unwrap()
        .iter()
        .map(|location| &location["range"]["start"]["line"])
        .collect();
    assert_eq!(lines, [8, 10, 10, 11]);
}

#[test]
fn a_name_is_changed_everywhere_it_is_used() {
    let mut editor = Editor::open(BELL);

    let renamed = editor.ask("textDocument/rename", (3, 6), json!({"newName": "pair"}));
    let edits = renamed["result"]["changes"][URI].as_array().unwrap();
    assert_eq!(edits.len(), 2);
    assert!(edits.iter().all(|edit| edit["newText"] == "pair"));

    for (place, name) in [
        ((3, 6), "gate"),
        ((3, 6), "a b"),
        ((3, 6), "pi"),
        ((3, 6), "h"),
        ((3, 6), "q"),
        ((5, 5), "pair"),
    ] {
        let refused = editor.ask("textDocument/rename", place, json!({"newName": name}));
        assert!(refused["error"]["message"].is_string(), "{name}");
    }
}

#[test]
fn a_name_alone_in_brackets_is_changed_without_them() {
    let mut editor = Editor::open("const int n = 2;\nbit[/* n */ n] c;\nint k = ( n );\n");

    let renamed = editor.ask("textDocument/rename", (1, 12), json!({"newName": "size"}));

    let edits = renamed["result"]["changes"][URI].as_array().unwrap();
    let mut places = Vec::new();
    for edit in edits {
        let (start, end) = (&edit["range"]["start"], &edit["range"]["end"]);
        places.push(format!(
            "{}:{}-{}",
            start["line"], start["character"], end["character"]
        ));
    }
    assert_eq!(places, ["0:10-11", "1:12-13", "2:10-11"]);
}

#[test]
fn the_outline_of_a_program_with_a_mistake_is_of_what_is_there() {
    let mut editor = Editor::open("\n\n\nint old = 1;\n");
    editor.change("bit new;\nbit c = ;\n");

    let answer = editor.ask("textDocument/documentSymbol", (0, 0), json!({}));

    let symbols = answer["result"].as_array().unwrap();
    assert_eq!(symbols.len(), 1);
    assert_eq!(symbols[0]["name"], "new");
}

#[test]
fn the_outline_has_the_names_of_the_program_and_not_those_inside_its_gates() {
    let mut editor = Editor::open(BELL);

    let answer = editor.ask("textDocument/documentSymbol", (0, 0), json!({}));

    let names: Vec<&Value> = answer["result"]
        .as_array()
        .unwrap()
        .iter()
        .map(|symbol| &symbol["name"])
        .collect();
    assert_eq!(names, ["bell", "q", "c"]);
}

#[test]
fn a_program_is_formatted_whole_and_only_if_it_parses() {
    let mut editor = Editor::open("qubit   q;h q;");
    let answer = editor.ask("textDocument/formatting", (0, 0), json!({}));
    assert_eq!(answer["result"][0]["newText"], "qubit q;\nh q;\n");
    assert_eq!(answer["result"][0]["range"]["end"]["character"], 14);

    for text in ["qubit q;\nh q;\n", "qubit   q"] {
        editor.change(text);
        let answer = editor.ask("textDocument/formatting", (0, 0), json!({}));
        assert_eq!(answer["result"], json!([]), "{text}");
    }
}

#[test]
fn a_program_is_drawn_for_the_page_and_its_width() {
    let mut editor = Editor::open(BELL);
    let bell = QuantumCircuit::from_qasm(BELL).unwrap();
    let pages = [
        (json!({}), Theme::Light, None),
        (json!({"theme": "light", "width": null}), Theme::Light, None),
        (
            json!({"theme": "dark", "width": 150}),
            Theme::Dark,
            Some(150.0),
        ),
    ];

    let mut drawings = Vec::new();
    for (params, theme, width) in pages {
        let answer = editor.draw(params);

        let options = SvgOptions {
            fold: None,
            width,
            theme,
            ..SvgOptions::default()
        };
        assert_eq!(answer["result"]["svg"], draw_svg(&bell, &options).unwrap());
        assert!(answer["result"]["reason"].is_null());
        drawings.push(answer);
    }
    assert_ne!(drawings[0], drawings[2]);
    let answer = editor.draw(json!({"theme": "blue"}));
    assert_eq!(answer["error"]["code"], -32602, "{answer}");
}

#[test]
fn a_circuit_that_is_not_drawn_has_the_reason() {
    let pulses = "defcalgrammar \"openpulse\";\ncal { port d0; \
        frame f = newframe(d0, 5e9, 0.0); play(f, constant(0.5, 40ns)); }";
    let loops = "qubit q;\nbit c = measure q;\nwhile (c) {\n    c = measure q;\n}\n";
    let cases = [
        ("", "there are no gates to draw"),
        ("qubit[2] q;", "there are no gates to draw"),
        (pulses, "there are no gates to draw"),
        (
            "qubit q;\nhadamard q;",
            "line 2: there is no gate named 'hadamard'",
        ),
        ("qubit q;\nreset q", "line 2: "),
        (
            loops,
            "line 3: this reads a bit whose value is known only in a run",
        ),
        (
            "qubit[101] q; reset q;",
            "a circuit of more than 100 qubits is not drawn",
        ),
    ];
    let mut editor = Editor::open("");
    for (program, reason) in cases {
        editor.change(program);

        let given = editor.get_reason();

        assert!(given.starts_with(reason), "{program}: {given}");
    }
}

/// The editor waits while a circuit is drawn.
#[test]
fn a_circuit_too_large_for_a_page_is_not_drawn() {
    let too_large = "a circuit of more than 1000 gates is not drawn";
    let mut editor = Editor::open("qubit q;\nfor int i in [1:1000] { reset q; }");
    assert!(editor.draw(json!({}))["result"]["svg"].is_string());

    editor.change("qubit q;\nfor int i in [1:1001] { reset q; }");
    assert_eq!(editor.get_reason(), too_large);

    let sides = "for int i in [1:400] { reset q; } } else { for int i in [1:700] { reset q; } }";
    editor.change(&format!("qubit q;\nbit c = measure q;\nif (c) {{ {sides}"));
    assert_eq!(editor.get_reason(), too_large);

    editor.change("for int i in [1:1000000000] { }");
    assert!(editor.get_reason().starts_with("line 1: the loops"));
}

#[test]
fn a_message_that_is_not_understood_is_refused_or_passed_over() {
    let mut server = Server::default();
    for (message, code) in [
        ("{", -32700),
        (r#"{"id": 1, "method": "textDocument/fold"}"#, -32601),
        (r#"{"id": 1, "method": "textDocument/hover"}"#, -32602),
        (
            r#"{"id": 1, "method": "textDocument/formatting",
                "params": {"textDocument": {"uri": "file:///none"}}}"#,
            -32602,
        ),
    ] {
        let answer: Value = serde_json::from_str(&server.receive(message)[0]).unwrap();
        assert_eq!(answer["error"]["code"], code, "{message}");
    }
    for message in [
        r#"{"method": "initialized", "params": {}}"#,
        r#"{"method": "textDocument/didOpen"}"#,
        r#"{"id": 7, "result": null}"#,
    ] {
        assert!(server.receive(message).is_empty(), "{message}");
    }
}

#[test]
fn the_server_ends_when_the_editor_says_so() {
    let mut server = Server::default();
    let answer = request(&mut server, "initialize", json!({"capabilities": {}}));
    assert_eq!(answer["result"]["serverInfo"]["name"], "qrace");
    assert!(!server.has_ended());

    request(&mut server, "shutdown", Value::Null);
    let refused = request(&mut server, "shutdown", Value::Null);
    assert_eq!(refused["error"]["code"], -32600);

    server.receive(r#"{"jsonrpc": "2.0", "method": "exit"}"#);

    assert!(server.has_ended());
}
