//! What a comment quotes from an accepted document stands there word for word. Tests take their
//! expected values from the rules, and their comments quote the sentence that a value rests on. So
//! a wrong quotation, a wrong document, or a rule that has changed since fails here. Whether the
//! section is the right one is for the reader.
//!
//! A quotation's source is the last one that its comment names before it, or the one right after
//! it, as in: "Ending the hand" in the rules. Where a quotation leaves something out, it has `...`
//! or `[...]`. Those whose comment names no source are not looked up.
//!
//! An issue or a pull request is a source too, by its number. Its text is on GitHub, so the test
//! for those is ignored until somebody asks for it: `cargo test --locked --test quotations --
//! --ignored`. It needs `gh`, signed in.

mod files;

use std::collections::HashMap;
use std::process::Command;

use files::{files_of_the_repository, read};

/// The documents that comments quote, each with the names they give it.
const DOCUMENTS: [(&str, &[&str]); 8] = [
    (
        "docs/rules/house-rules.md",
        &["house-rules.md", "the rules", "The rules", "house rules"],
    ),
    (
        "docs/rules/worked-answers.md",
        &[
            "worked-answers.md",
            "Key",
            "the key",
            "The key",
            "answer key",
        ],
    ),
    ("docs/rules/first-hand.md", &["first-hand.md"]),
    ("docs/rules/verification.md", &["verification.md"]),
    ("docs/foundation/play.md", &["play.md"]),
    ("docs/foundation/people.md", &["people.md"]),
    ("docs/foundation/club.md", &["club.md"]),
    ("docs/foundation/engineering.md", &["engineering.md"]),
];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Source {
    /// Its place in `DOCUMENTS`.
    Document(usize),
    /// Its number.
    Issue(u32),
}

#[derive(Debug, PartialEq)]
struct Quotation {
    line: usize,
    source: Option<Source>,
    words: String,
}

/// Where `words` stand in `text` whole, and not as part of a longer word, name or number. "can" is
/// not in "can't". Another apostrophe may follow, as in "the owner's".
fn places<'a>(text: &'a str, words: &'a str) -> impl Iterator<Item = usize> {
    let goes_on = |c: char| c.is_alphanumeric() || c == '-' || c == '_';
    let places = text.match_indices(words).map(|(at, _)| at);
    places.filter(move |at| {
        let after = &text[at + words.len()..];
        !text[..*at].ends_with(goes_on) && !after.starts_with(goes_on) && !after.starts_with("'t")
    })
}

/// Every source that `text` names and where, in order.
fn sources(text: &str) -> Vec<(usize, Source)> {
    let mut named = Vec::new();
    for (index, (_, names)) in DOCUMENTS.iter().enumerate() {
        for name in *names {
            named.extend(places(text, name).map(|at| (at, Source::Document(index))));
        }
    }
    for (at, _) in text.match_indices('#') {
        let after = &text[at + 1..];
        let digits = after.len() - after.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        if let Ok(number) = after[..digits].parse() {
            named.push((at, Source::Issue(number)));
        }
    }
    named.sort_by_key(|(at, _)| *at);
    named
}

/// The source that `text` opens with, as "in the rules" does.
fn source_right_after(text: &str) -> Option<Source> {
    let text = text.strip_prefix("in ").or(text.strip_prefix("of "))?;
    let text = text.trim_start_matches('`');
    let text = text.trim_start_matches("docs/rules/");
    let text = text.trim_start_matches("docs/foundation/");
    let (at, source) = *sources(text).first()?;
    (at == 0).then_some(source)
}

/// `text` on one line, with one space between words.
fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Each run of comment lines of one kind, with the number of its first line.
fn comments(rust: &str) -> Vec<(usize, String)> {
    let mut found: Vec<(usize, String)> = Vec::new();
    let mut before = None;
    for (index, line) in rust.lines().enumerate() {
        let line = line.trim_start();
        let kind = ["///", "//!", "//"]
            .into_iter()
            .find(|kind| line.starts_with(kind));
        if let Some(kind) = kind {
            let words = &line[kind.len()..];
            match found.last_mut() {
                Some((_, text)) if before == Some(kind) => {
                    text.push('\n');
                    text.push_str(words);
                }
                _ => found.push((index + 1, words.to_owned())),
            }
        }
        before = kind;
    }
    found
}

fn quotations(rust: &str) -> Vec<Quotation> {
    let mut found = Vec::new();
    for (first_line, text) in comments(rust) {
        // What stands between quotation marks is every second piece.
        let pieces: Vec<&str> = text.split('"').collect();
        let (mut line, mut named_before) = (first_line, None);
        for (index, piece) in pieces.iter().enumerate() {
            if index % 2 == 0 {
                let named = sources(&one_line(piece)).last().map(|(_, source)| *source);
                named_before = named.or(named_before);
            } else {
                // In `"A" and from "B" in the rules` both are from the rules.
                let following = pieces[index + 1..].iter().step_by(2);
                let after = following
                    .map(|it| one_line(it))
                    .find(|it| it != "and" && it != "and from");
                found.push(Quotation {
                    line,
                    source: after
                        .and_then(|it| source_right_after(&it))
                        .or(named_before),
                    words: one_line(piece),
                });
            }
            line += piece.matches('\n').count();
        }
    }
    found
}

/// The words alone: no Markdown emphasis, small letters, on one line. Every mark is a straight
/// apostrophe, because a quotation within a quotation has other marks than its source gives it.
fn plain(text: &str) -> String {
    let text = text.replace(['*', '`'], "");
    let text = text.replace(['\u{2019}', '\u{201c}', '\u{201d}', '"'], "'");
    one_line(&text).to_lowercase()
}

/// The first part of a quotation that `document`, already plain, does not hold after the others.
fn missing(words: &str, document: &str) -> Option<String> {
    let mut rest = document;
    let words = plain(words).replace("[...]", "...");
    for part in words.split("...") {
        let part = part.trim().trim_end_matches(['.', ',', ';', ':']);
        if part.is_empty() {
            continue;
        }
        match places(rest, part).next() {
            Some(at) => rest = &rest[at + part.len()..],
            None => return Some(part.to_owned()),
        }
    }
    None
}

/// Looks up every quotation in the repository's Rust whose source `text_of` knows, by its name and
/// its text in `plain` words. It fails if one is wrong, and returns the sources that it looked in.
fn look_up(mut text_of: impl FnMut(Source) -> Option<(String, String)>) -> Vec<Source> {
    let (mut looked_in, mut wrong) = (Vec::new(), Vec::new());
    for path in files_of_the_repository(|path| path.extension().is_some_and(|it| it == "rs")) {
        for Quotation {
            line,
            source,
            words,
        } in quotations(&read(&path))
        {
            let Some((source, (name, text))) = source.and_then(|it| Some((it, text_of(it)?)))
            else {
                continue;
            };
            looked_in.push(source);
            if let Some(part) = missing(&words, &text) {
                let path = path.display();
                wrong.push(format!("{path}:{line}: {name} does not hold \"{part}\""));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "quote the source word for word, name the one that holds it before the quotation, or \
         take the marks off words that are not quoted:\n{}",
        wrong.join("\n")
    );
    looked_in
}

#[test]
fn every_quotation_of_a_document_stands_in_it() {
    let documents = DOCUMENTS.map(|(path, _)| (path.to_owned(), plain(&read(path))));
    let looked_in = look_up(|source| match source {
        Source::Document(index) => Some(documents[index].clone()),
        Source::Issue(_) => None,
    });
    let [house_rules, worked_answers] = [0, 1].map(Source::Document);
    assert!(looked_in.contains(&house_rules) && looked_in.contains(&worked_answers));
}

/// What stands on GitHub under this number: its title, its text and its comments.
fn on_github(number: u32) -> String {
    let asked = Command::new("gh")
        .args(["issue", "view", &number.to_string()])
        .args(["--json", "title,body,comments"])
        .args(["--jq", ".title, .body, .comments[].body"])
        .output()
        .expect("gh runs");
    let error = String::from_utf8_lossy(&asked.stderr);
    assert!(asked.status.success(), "gh cannot read #{number}: {error}");
    String::from_utf8(asked.stdout).expect("text")
}

#[test]
#[ignore = "asks GitHub: cargo test --locked --test quotations -- --ignored"]
fn every_quotation_of_an_issue_stands_in_it() {
    let mut issues = HashMap::new();
    let looked_in = look_up(|source| match source {
        Source::Document(_) => None,
        Source::Issue(number) => {
            let text = issues.entry(number);
            let text = text.or_insert_with(|| plain(&on_github(number)));
            Some((format!("#{number}"), text.clone()))
        }
    });
    println!("{} quotations looked up", looked_in.len());
    assert!(!looked_in.is_empty());
}

/// The source and the words of every quotation in these comment lines.
fn read_as(lines: &[&str]) -> Vec<(Option<Source>, String)> {
    let found = quotations(&lines.join("\n"));
    found.into_iter().map(|it| (it.source, it.words)).collect()
}

const RULES: Option<Source> = Some(Source::Document(0));
const KEY: Option<Source> = Some(Source::Document(1));

#[test]
fn a_quotation_belongs_to_the_last_source_named_before_it() {
    let lines = [
        "/// Key, \"One\": \"two",
        "/// three\". `house-rules.md`, \"Four\": \"five\", and #36: \"six\".",
    ];
    let expected = [
        (KEY, "One"),
        (KEY, "two three"),
        (RULES, "Four"),
        (RULES, "five"),
        (Some(Source::Issue(36)), "six"),
    ];
    assert_eq!(
        read_as(&lines),
        expected.map(|(from, it)| (from, it.to_owned()))
    );
}

#[test]
fn a_source_right_after_a_quotation_is_its_source_and_the_next_ones() {
    let lines = [
        "// The key gives none. From \"one\" and \"two\" in",
        "// the rules: \"three\".",
    ];
    let expected = [(RULES, "one"), (RULES, "two"), (RULES, "three")];
    assert_eq!(
        read_as(&lines),
        expected.map(|(from, it)| (from, it.to_owned()))
    );
}

#[test]
fn a_source_after_two_quotations_is_the_source_of_both() {
    for between in ["and", "and from"] {
        let line = format!("// From \"one\" {between} \"two\" in the rules.");
        let expected = [(RULES, "one".to_owned()), (RULES, "two".to_owned())];
        assert_eq!(read_as(&[&line]), expected, "{between}");
    }
}

#[test]
fn a_comment_names_no_source_for_another_or_with_part_of_a_word() {
    let lines = [
        "/// The rules.",
        "fn one() {}",
        "/// `KeyCode` and \"one\".",
    ];
    assert_eq!(read_as(&lines), [(None, "one".to_owned())]);
}

#[test]
fn a_quotation_stands_on_the_line_where_it_opens() {
    let found = quotations("fn one() {}\n\n/// A line,\n/// and \"one\n/// two\", \"three\".");
    let lines: Vec<usize> = found.iter().map(|it| it.line).collect();
    assert_eq!(lines, [4, 5]);
}

#[test]
fn a_quotation_cuts_no_word_or_number_short() {
    let document = plain("The pot is 88. A cannot raise to 4\u{2013}100.");
    let whole = |words| missing(words, &document).is_none();
    assert!(whole("88. A cannot raise"));
    let cut = ["the pot is 8", "a can", "raise to 4\u{2013}10", "8"];
    assert_eq!(cut.map(whole), [false; 4]);
    let document = plain("The owner can\u{2019}t speak.");
    assert_eq!(
        missing("the owner can", &document).as_deref(),
        Some("the owner can")
    );
}

#[test]
fn a_quotation_within_a_quotation_may_have_other_marks() {
    let document = plain("**\"Back\"** returns, and \u{201c}Deal\u{201d} is open.");
    assert_eq!(
        missing("'Back' returns, and 'Deal' is open", &document),
        None
    );
}

#[test]
fn a_quotation_is_word_for_word_but_for_what_it_says_it_leaves_out() {
    let document = plain("A raise **to** a total sets\nthe member\u{2019}s target. Then stop.");
    let missing = |words| missing(words, &document);
    assert_eq!(
        missing("a raise to a total sets the member's target,"),
        None
    );
    assert_eq!(missing("A raise [...] sets ... then stop."), None);
    assert_eq!(
        missing("a raise to the total").as_deref(),
        Some("a raise to the total")
    );
    assert_eq!(
        missing("then stop [...] a raise").as_deref(),
        Some("a raise")
    );
}
