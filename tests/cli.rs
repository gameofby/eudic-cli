use std::process::{Command, Output};

use mockito::{Matcher, Server};
use serde_json::{Value, json};

fn cli() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_eudic"));
    command.env_remove("EUDIC_API_TOKEN");
    command.env_remove("EUDIC_API_BASE_URL");
    command
}

fn run(server: &Server, args: &[&str]) -> Output {
    cli()
        .env("EUDIC_API_BASE_URL", server.url())
        .env("EUDIC_API_TOKEN", "test-token")
        .args(args)
        .output()
        .unwrap()
}

fn assert_json(output: Output, expected: Value) {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stderr.is_empty());
    assert_eq!(
        serde_json::from_slice::<Value>(&output.stdout).unwrap(),
        expected
    );
}

#[test]
fn lists_studylists_as_json() {
    let mut server = Server::new();
    let response = json!({
        "data": [{"id": "0", "language": "en", "name": "我的生词本"}],
        "message": ""
    });
    let request = server
        .mock("GET", "/api/open/v1/studylist/category")
        .match_query(Matcher::UrlEncoded("language".into(), "en".into()))
        .match_header("authorization", "NIS test-token")
        .with_header("content-type", "application/json")
        .with_body(response.to_string())
        .create();

    assert_json(run(&server, &["studylists", "list"]), response);
    request.assert();
}

fn assert_empty(output: Output) {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stdout.is_empty());
    assert!(output.stderr.is_empty());
}

fn expect_write(server: &mut Server, method: &str, resource: &str, body: Value) -> mockito::Mock {
    server
        .mock(
            method,
            format!("/api/open/v1/studylist/{resource}").as_str(),
        )
        .match_header("authorization", "NIS test-token")
        .match_header("content-type", "application/json")
        .match_body(Matcher::Json(body))
}

#[test]
fn creates_renames_and_deletes_a_studylist() {
    let mut server = Server::new();
    let id = "132314173819830130";
    let response = json!({"data": {"id": id, "language": "fr", "name": "À revoir"}, "message": ""});
    let create = expect_write(
        &mut server,
        "POST",
        "category",
        json!({
            "language": "fr", "name": "À revoir"
        }),
    )
    .with_status(201)
    .with_body(response.to_string())
    .create();
    assert_json(
        run(
            &server,
            &["--language", "fr", "studylists", "create", "À revoir"],
        ),
        response,
    );
    create.assert();

    let response = json!({"message": "分类重命名成功"});
    let rename = expect_write(
        &mut server,
        "PATCH",
        "category",
        json!({
            "id": id, "language": "fr", "name": "À lire"
        }),
    )
    .with_status(201)
    .with_body(response.to_string())
    .create();
    assert_json(
        run(
            &server,
            &["studylists", "rename", id, "À lire", "--language", "fr"],
        ),
        response,
    );
    rename.assert();

    let delete = expect_write(
        &mut server,
        "DELETE",
        "category",
        json!({
            "id": id, "language": "fr", "name": "À lire"
        }),
    )
    .with_status(204)
    .create();
    assert_empty(run(
        &server,
        &["studylists", "delete", id, "À lire", "--language", "fr"],
    ));
    delete.assert();
}

fn expect_read(server: &mut Server, resource: &str, query: &[(&str, &str)]) -> mockito::Mock {
    let query = query
        .iter()
        .map(|&(key, value)| Matcher::UrlEncoded(key.into(), value.into()))
        .collect();
    server
        .mock("GET", format!("/api/open/v1/studylist/{resource}").as_str())
        .match_query(Matcher::AllOf(query))
        .match_header("authorization", "NIS test-token")
}

#[test]
fn lists_and_changes_words_in_a_studylist() {
    let mut server = Server::new();
    let response = json!({"message": "Added two words"});
    let add = expect_write(
        &mut server,
        "POST",
        "words",
        json!({
            "category_id": "42", "language": "en", "words": ["café", "take action"]
        }),
    )
    .with_status(201)
    .with_body(response.to_string())
    .create();
    assert_json(
        run(&server, &["words", "add", "42", "café", "take action"]),
        response,
    );
    add.assert();

    let response = json!({"data": [{"word": "take action", "star": 1}], "message": ""});
    let list = expect_read(
        &mut server,
        "words",
        &[
            ("language", "en"),
            ("category_id", "42"),
            ("page", "1"),
            ("page_size", "2"),
        ],
    )
    .with_body(response.to_string())
    .create();
    assert_json(
        run(
            &server,
            &["words", "list", "42", "--page", "1", "--page-size", "2"],
        ),
        response,
    );
    list.assert();

    let remove = expect_write(
        &mut server,
        "DELETE",
        "words",
        json!({
            "category_id": "42", "language": "en", "words": ["café", "take action"]
        }),
    )
    .with_status(204)
    .create();
    assert_empty(run(
        &server,
        &["words", "remove", "42", "café", "take action"],
    ));
    remove.assert();
}

#[test]
fn puts_and_gets_a_single_word_with_its_context() {
    let mut server = Server::new();
    let response = json!({"message": "Saved"});
    let put = expect_write(
        &mut server,
        "POST",
        "word",
        json!({
            "language": "de", "word": "Bär & Co.", "star": 3,
            "context_line": "Der Bär schläft.", "category_ids": [0, 132314173819830130_i64]
        }),
    )
    .with_status(201)
    .with_body(response.to_string())
    .create();
    assert_json(
        run(
            &server,
            &[
                "words",
                "save",
                "Bär & Co.",
                "--star",
                "3",
                "--context",
                "Der Bär schläft.",
                "--category-id",
                "0",
                "--category-id",
                "132314173819830130",
                "--language",
                "de",
            ],
        ),
        response,
    );
    put.assert();

    let response = json!({"word": "Bär & Co.", "category_ids": [0, 132314173819830130_i64]});
    let get = expect_read(
        &mut server,
        "word",
        &[("language", "de"), ("word", "Bär & Co.")],
    )
    .with_body(response.to_string())
    .create();
    assert_json(
        run(&server, &["words", "get", "Bär & Co.", "--language", "de"]),
        response,
    );
    get.assert();
}

#[test]
fn writes_reads_and_deletes_notes() {
    let mut server = Server::new();
    let response = json!({"message": "Saved"});
    let save = expect_write(
        &mut server,
        "POST",
        "note",
        json!({
            "language": "es", "word": "café", "note": "First line\n第二行"
        }),
    )
    .with_status(201)
    .with_body(response.to_string())
    .create();
    assert_json(
        run(
            &server,
            &[
                "notes",
                "save",
                "café",
                "First line\n第二行",
                "--language",
                "es",
            ],
        ),
        response,
    );
    save.assert();

    let response =
        json!({"data": [{"word": "café", "note": "First line\n第二行", "language": "es"}]});
    let list = expect_read(
        &mut server,
        "notes",
        &[("language", "es"), ("page", "3"), ("page_size", "20")],
    )
    .with_body(response.to_string())
    .create();
    assert_json(
        run(
            &server,
            &[
                "notes",
                "list",
                "--language",
                "es",
                "--page",
                "3",
                "--page-size",
                "20",
            ],
        ),
        response,
    );
    list.assert();

    let response = json!({"message": "Deleted"});
    let delete = expect_write(
        &mut server,
        "DELETE",
        "note",
        json!({
            "language": "es", "word": "café"
        }),
    )
    .with_status(201)
    .with_body(response.to_string())
    .create();
    assert_json(
        run(&server, &["notes", "delete", "café", "--language", "es"]),
        response,
    );
    delete.assert();

    let response = json!({"data": {"word": "café", "note": null, "language": "es"}, "message": ""});
    let get = expect_read(&mut server, "note", &[("language", "es"), ("word", "café")])
        .with_body(response.to_string())
        .create();
    assert_json(
        run(&server, &["notes", "get", "café", "--language", "es"]),
        response,
    );
    get.assert();
}

#[test]
fn help_and_version_work_without_credentials() {
    for (args, expected) in [
        (&["--help"][..], "Manage Eudic studylists, words, and notes"),
        (
            &["--version"][..],
            concat!("eudic ", env!("CARGO_PKG_VERSION")),
        ),
        (&["notes", "save", "--help"][..], "Save a note for a word"),
    ] {
        let output = cli().args(args).output().unwrap();
        assert!(output.status.success());
        assert!(output.stderr.is_empty());
        assert!(String::from_utf8(output.stdout).unwrap().contains(expected));
    }
}

#[test]
fn missing_token_and_invalid_arguments_fail_before_sending_requests() {
    let output = cli()
        .env("EUDIC_API_BASE_URL", "http://127.0.0.1:1")
        .args(["studylists", "list"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .contains("Set EUDIC_API_TOKEN")
    );

    for args in [
        &["studylists", "list", "--language", "xx"][..],
        &["notes", "list", "--page-size", "0"][..],
        &["words", "list", "0", "--page", "-1"][..],
        &["words", "add", "0"][..],
        &["words", "save", "book", "--star", "many"][..],
    ] {
        let output = cli().args(args).output().unwrap();
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert!(output.stdout.is_empty());
        assert!(!output.stderr.is_empty());
    }
}

#[test]
fn accepts_a_prefixed_token_and_reports_eudic_errors_without_leaking_it() {
    let mut server = Server::new();
    let request = expect_read(&mut server, "category", &[("language", "en")])
        .with_status(401)
        .with_body(r#"{"message":"Rejected NIS test-token"}"#)
        .create();
    let output = cli()
        .env("EUDIC_API_BASE_URL", server.url())
        .env("EUDIC_API_TOKEN", "NIS test-token")
        .args(["studylists", "list"])
        .output()
        .unwrap();
    request.assert();
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    let error = String::from_utf8(output.stderr).unwrap();
    assert!(error.contains("HTTP 401"));
    assert!(!error.contains("test-token"));
}

#[test]
fn reports_malformed_response_json() {
    let mut server = Server::new();
    let request = expect_read(&mut server, "category", &[("language", "en")])
        .with_body("not JSON")
        .create();
    let output = run(&server, &["studylists", "list"]);
    request.assert();
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .contains("Cannot read the Eudic JSON response")
    );
}

#[test]
fn refuses_redirects() {
    let mut server = Server::new();
    let redirect = expect_read(&mut server, "category", &[("language", "en")])
        .with_status(302)
        .with_header("location", "/redirected")
        .create();
    let destination = server.mock("GET", "/redirected").expect(0).create();
    let output = run(&server, &["studylists", "list"]);
    redirect.assert();
    destination.assert();
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .contains("HTTP 302")
    );
}

#[cfg(target_os = "macos")]
#[test]
fn login_help_describes_keychain_without_opening_a_dialog() {
    for args in [&["auth", "login", "--help"][..], &["login", "--help"]] {
        let output = cli().args(args).output().unwrap();
        assert!(output.status.success());
        assert!(
            String::from_utf8(output.stdout)
                .unwrap()
                .contains("Keychain")
        );
    }
}

#[test]
fn auth_status_checks_credentials_without_printing_account_data() {
    let mut server = Server::new();
    let request = server
        .mock("GET", "/api/open/v1/studylist/category?language=en")
        .match_header("authorization", "NIS test-token")
        .with_body(r#"{"data":[{"name":"Private studylist"}]}"#)
        .create();

    assert_json(
        run(&server, &["auth", "status"]),
        json!({"authenticated": true}),
    );
    request.assert();
    request.remove();

    let rejected = server
        .mock("GET", "/api/open/v1/studylist/category?language=en")
        .match_header("authorization", "NIS test-token")
        .with_status(401)
        .with_body("test-token")
        .create();
    let output = run(&server, &["auth", "status"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    let error = String::from_utf8(output.stderr).unwrap();
    assert!(error.contains("HTTP 401"));
    assert!(!error.contains("test-token"));
    rejected.assert();
}

#[test]
fn help_explains_the_workflow_without_credentials() {
    let output = cli().arg("help").output().unwrap();
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    let guide = String::from_utf8(output.stdout).unwrap();
    for item in [
        "EUDIC_API_TOKEN",
        "studylists list",
        "words list 0",
        "--page-size",
        "notes save",
        "words remove",
        "JSON",
        "exit status",
        "eudic help words save",
    ] {
        assert!(guide.contains(item), "Missing guidance for {item}");
    }
}
