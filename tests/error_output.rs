//! Errors follow the output format: JSON output gets the error envelope on the
//! last line of stderr, text output gets a message for people.

use assert_cmd::Command;
use serde_json::Value;
use tempfile::TempDir;

struct Failure {
    code: Option<i32>,
    stdout: String,
    stderr: String,
}

impl Failure {
    /// The error object from the envelope on the last line of stderr.
    fn envelope(&self) -> Value {
        let line = self.stderr.lines().last().expect("a line on stderr");
        let document: Value = serde_json::from_str(line)
            .unwrap_or_else(|e| panic!("last stderr line is not JSON ({e}): {}", self.stderr));
        document["error"].clone()
    }

    fn message(&self) -> String {
        self.envelope()["message"]
            .as_str()
            .expect("a message")
            .to_owned()
    }
}

/// Run `zoom` without any configuration. Stdout is not a terminal here.
fn run(args: &[&str], env: &[(&str, &str)]) -> Failure {
    let config_home = TempDir::new().expect("temp config home");
    let output = Command::cargo_bin("zoom")
        .expect("zoom binary")
        .env("XDG_CONFIG_HOME", config_home.path())
        .env_remove("ZOOM_ACCOUNT_ID")
        .env_remove("ZOOM_CLIENT_ID")
        .env_remove("ZOOM_CLIENT_SECRET")
        .env_remove("ZOOM_PROFILE")
        .env_remove("ZOOM_OUTPUT")
        .envs(env.iter().copied())
        .args(args)
        .output()
        .expect("zoom runs");
    Failure {
        code: output.status.code(),
        stdout: String::from_utf8(output.stdout).expect("UTF-8 stdout"),
        stderr: String::from_utf8(output.stderr).expect("UTF-8 stderr"),
    }
}

#[test]
fn json_error_names_the_missing_arguments() {
    for (args, missing) in [
        (&["meetings", "summary"][..], &["<MEETING_ID>"][..]),
        (&["recordings", "start"], &["<MEETING_ID>"]),
        (&["meetings", "create"], &["--topic <TOPIC>"]),
        (&["reports", "meetings"], &["--from <FROM>"]),
    ] {
        let failure = run(args, &[]);
        assert_eq!(failure.code, Some(2), "{args:?}");
        assert_eq!(failure.stdout, "", "{args:?}");
        assert_eq!(failure.envelope()["kind"], "invalid_input", "{args:?}");
        let message = failure.message();
        // The usage line lists every argument; only the part before it says what is missing.
        let (diagnostic, _) = message.split_once("Usage:").expect("a usage line");
        assert!(
            diagnostic.starts_with("the following required arguments were not provided:"),
            "{message}"
        );
        for argument in missing {
            assert!(diagnostic.contains(argument), "{args:?}: {message}");
        }
    }
}

#[test]
fn json_error_keeps_suggestions_and_possible_values() {
    let typo = run(&["meetings", "gett", "1"], &[]).message();
    assert!(typo.starts_with("unrecognized subcommand 'gett'"), "{typo}");
    assert!(
        typo.contains("a similar subcommand exists: 'get'"),
        "{typo}"
    );

    let value = run(&["--output", "xml", "meetings", "list"], &[]).message();
    assert!(value.contains("invalid value 'xml'"), "{value}");
    assert!(value.contains("auto, text, json"), "{value}");
}

#[test]
fn json_error_says_that_a_subcommand_is_missing() {
    for (args, command, available) in [
        (&[][..], "'zoom'", "recordings"),
        (&["meetings"], "'zoom meetings'", "summary"),
        (&["meetings", "--json"], "'zoom meetings'", "summary"),
    ] {
        let failure = run(args, &[]);
        assert_eq!(failure.code, Some(2), "{args:?}");
        let message = failure.message();
        assert!(
            message.starts_with(&format!("{command} requires a subcommand")),
            "{args:?}: {message}"
        );
        assert!(message.contains(available), "{args:?}: {message}");
    }
}

#[test]
fn text_output_reports_argument_errors_for_people() {
    for (args, env) in [
        (&["meetings", "summary", "-o", "text"][..], &[][..]),
        (&["-otext", "meetings", "summary"], &[]),
        (&["--output=text", "meetings", "summary"], &[]),
        (&["meetings", "summary"], &[("ZOOM_OUTPUT", "text")]),
    ] {
        let failure = run(args, env);
        assert_eq!(failure.code, Some(2), "{args:?}");
        assert_eq!(failure.stdout, "", "{args:?}");
        assert!(
            failure
                .stderr
                .starts_with("error: the following required arguments were not provided:"),
            "{args:?}: {}",
            failure.stderr
        );
        assert!(failure.stderr.contains("<MEETING_ID>"), "{args:?}");
        assert!(!failure.stderr.contains('{'), "{}", failure.stderr);
    }
}

#[test]
fn text_output_lists_the_subcommands_for_a_bare_command() {
    for (args, message, subcommands) in [
        (
            &[][..],
            "error: 'zoom' requires a subcommand",
            "[subcommands: meetings, recordings,",
        ),
        (
            &["meetings"],
            "error: 'zoom meetings' requires a subcommand",
            "[subcommands: list, get,",
        ),
    ] {
        let failure = run(args, &[("ZOOM_OUTPUT", "text")]);
        assert_eq!(failure.code, Some(2), "{args:?}");
        for part in [message, subcommands] {
            assert!(failure.stderr.contains(part), "{part}: {}", failure.stderr);
        }
        assert!(!failure.stderr.contains("\"error\""), "{}", failure.stderr);
    }
}

#[test]
fn the_format_flags_win_over_the_environment() {
    let text = &[("ZOOM_OUTPUT", "text")];
    run(&["meetings", "summary", "--json"], text).envelope();
    run(&["meetings", "summary", "-o", "json"], text).envelope();
}

#[test]
fn command_errors_follow_the_output_format() {
    let credentials = &[
        ("ZOOM_ACCOUNT_ID", "account"),
        ("ZOOM_CLIENT_ID", "client"),
        ("ZOOM_CLIENT_SECRET", "secret"),
    ];

    let json = run(&["meetings", "delete", "1"], credentials);
    assert_eq!(json.code, Some(2));
    assert_eq!(json.envelope()["kind"], "confirmation_required");
    assert_eq!(json.envelope()["hint"], "Pass --yes to confirm.");

    let text = run(&["meetings", "delete", "1", "-o", "text"], credentials);
    assert_eq!(text.code, Some(2));
    assert_eq!(
        text.stderr,
        "error: Deleting a meeting is irreversible.\nPass --yes to confirm.\n"
    );
}

#[test]
fn configuration_errors_follow_the_output_format() {
    for (args, code) in [
        (&["meetings", "get", "1"][..], 2),
        (&["profile", "use", "no-such-profile"], 1),
    ] {
        let json = run(args, &[]);
        assert_eq!(json.code, Some(code), "{args:?}");
        let message = json.message();

        let text = run(args, &[("ZOOM_OUTPUT", "text")]);
        assert_eq!(text.code, Some(code), "{args:?}");
        assert!(
            text.stderr.starts_with(&format!("error: {message}\n")),
            "{args:?}: {}",
            text.stderr
        );
        assert!(!text.stderr.contains('{'), "{args:?}: {}", text.stderr);
    }
}

#[test]
fn help_and_version_are_not_errors() {
    for (args, expected) in [
        (&["--help"][..], "Usage: zoom [OPTIONS]"),
        (&["meetings", "--help"], "Usage: zoom meetings [OPTIONS]"),
        (&["--version"], concat!("zoom ", env!("CARGO_PKG_VERSION"))),
    ] {
        let outcome = run(args, &[]);
        assert_eq!(outcome.code, Some(0), "{args:?}");
        assert!(outcome.stdout.contains(expected), "{}", outcome.stdout);
        assert_eq!(outcome.stderr, "", "{args:?}");
    }
}
