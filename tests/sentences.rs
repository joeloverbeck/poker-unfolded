//! A sentence that a branch adds to the program stands whole in a test. The owner reads these
//! sentences and decides by them, and a test that looks for a piece of one passes when the rest
//! says the opposite. `scripts/check` runs the comparison with main:
//! `cargo test --locked --test sentences -- --ignored`. It is ignored otherwise, or it would catch
//! every fault that is planted in a sentence, also one that no other test sees.
//!
//! It reads string literals, and cuts each where a value is put in. What it cannot see is left to
//! the reviewer: a label of one word, a sentence that the program joins from pieces, and whether
//! the test that holds a sentence compares it with anything.

mod files;

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::Command;

use files::{files_of_the_repository, read, root};
use proc_macro2::{Delimiter, TokenStream, TokenTree};

/// What the scripted members say in a trial evening. No test holds it, on purpose: any other line
/// would do as well.
const DIALOGUE: &str = "scripted-members/src/lines.rs";

/// What follows these is for whoever repairs the program.
const FOR_DEVELOPERS: [&str; 11] = [
    "assert",
    "assert_eq",
    "assert_ne",
    "debug_assert",
    "debug_assert_eq",
    "debug_assert_ne",
    "expect",
    "panic",
    "todo",
    "unimplemented",
    "unreachable",
];

/// A piece of a string literal between the values that are put in, on one line.
#[derive(Clone, Debug, PartialEq)]
struct Sentence {
    path: PathBuf,
    line: usize,
    words: String,
}

/// Whom a string literal is for, as far as its own file tells.
#[derive(Clone, Copy, PartialEq)]
enum For {
    Owner,
    Developers,
    Tests,
}

/// The string literals of one file, each with its line.
#[derive(Default)]
struct Literals {
    all: Vec<(For, usize, String)>,
    /// The modules that only the tests have, whose files are elsewhere.
    test_modules: Vec<String>,
}

/// The words of `literal` on one line, cut where `{...}` puts a value in.
fn pieces(literal: &str) -> impl Iterator<Item = String> {
    let cut = literal.split(['{', '}']).step_by(2);
    cut.map(one_line)
}

/// Without the marks for bold print, which a test may leave out.
fn one_line(text: &str) -> String {
    let text = text.replace('*', "");
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn is_a_sentence(piece: &str) -> bool {
    let words = piece.split(' ');
    words.filter(|it| it.contains(char::is_alphabetic)).count() >= 2
}

impl Literals {
    fn of(path: &Path, rust: &str) -> Self {
        let tokens: TokenStream = rust
            .parse()
            .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
        let mut found = Self::default();
        found.read(tokens, For::Owner);
        found
    }

    fn read(&mut self, tokens: TokenStream, reader: For) {
        let tokens: Vec<TokenTree> = tokens.into_iter().collect();
        // Whether a `#[cfg(test)]` came just before, whose item has not ended yet.
        let mut for_tests = false;
        for (at, token) in tokens.iter().enumerate() {
            let before = |back: usize| at.checked_sub(back).map(|at| &tokens[at]);
            match token {
                TokenTree::Group(group)
                    if is(before(1), '#') || is(before(1), '!') && is(before(2), '#') =>
                {
                    for_tests |= group.stream().to_string().replace(' ', "") == "cfg(test)";
                }
                TokenTree::Group(group) => {
                    let named = if is(before(1), '!') {
                        before(2)
                    } else {
                        before(1)
                    };
                    let for_developers = matches!(named, Some(TokenTree::Ident(name))
                        if FOR_DEVELOPERS.contains(&name.to_string().as_str()));
                    let reader = match reader {
                        _ if for_tests => For::Tests,
                        For::Owner if for_developers => For::Developers,
                        reader => reader,
                    };
                    self.read(group.stream(), reader);
                    for_tests &= group.delimiter() != Delimiter::Brace;
                }
                TokenTree::Punct(mark) if mark.as_char() == ';' => for_tests = false,
                TokenTree::Ident(name) if for_tests && is_ident(before(1), "mod") => {
                    self.test_modules.push(name.to_string());
                }
                TokenTree::Literal(literal) => {
                    if let syn::Lit::Str(text) = syn::Lit::new(literal.clone()) {
                        let reader = if for_tests { For::Tests } else { reader };
                        let line = literal.span().start().line;
                        self.all.push((reader, line, text.value()));
                    }
                }
                _ => {}
            }
        }
    }
}

fn is(token: Option<&TokenTree>, mark: char) -> bool {
    matches!(token, Some(TokenTree::Punct(it)) if it.as_char() == mark)
}

fn is_ident(token: Option<&TokenTree>, name: &str) -> bool {
    matches!(token, Some(TokenTree::Ident(it)) if it == name)
}

/// Where the modules of the file at `path` have their files.
fn folder_of_modules(path: &Path) -> PathBuf {
    let holds_its_folder = ["lib.rs", "main.rs", "mod.rs"]
        .iter()
        .any(|it| path.ends_with(it));
    if holds_its_folder {
        path.with_file_name("")
    } else {
        path.with_extension("")
    }
}

/// Every sentence of the program that stands whole in no string literal of a test. `files` are all
/// the Rust of the repository, by path and text.
fn untested(files: &[(PathBuf, String)]) -> Vec<Sentence> {
    let read: Vec<(&PathBuf, Literals)> = files
        .iter()
        .map(|(path, rust)| (path, Literals::of(path, rust)))
        .collect();
    let modules: Vec<PathBuf> = read
        .iter()
        .flat_map(|(path, literals)| {
            let folder = folder_of_modules(path);
            literals.test_modules.iter().map(move |it| folder.join(it))
        })
        .collect();
    let is_test = |path: &Path| {
        path.iter().any(|it| it == "tests")
            || modules
                .iter()
                .any(|it| path.starts_with(it) || path == it.with_extension("rs"))
    };

    let mut tests = Vec::new();
    let mut program = Vec::new();
    for (path, literals) in read {
        let is_test = is_test(path);
        let is_shown = !path.starts_with("examples") && path != Path::new(DIALOGUE);
        for (reader, line, text) in literals.all {
            if is_test || reader == For::Tests {
                tests.push(one_line(&text));
            } else if is_shown && reader == For::Owner {
                let sentences = pieces(&text).filter(|it| is_a_sentence(it));
                program.extend(sentences.map(|words| Sentence {
                    path: path.clone(),
                    line,
                    words,
                }));
            }
        }
    }
    program.retain(|it| !tests.iter().any(|test| test.contains(&it.words)));
    program
}

/// The sentences that stand in no test now, and are new or have lost the test that held them.
fn newly_untested(before: &[(PathBuf, String)], now: &[(PathBuf, String)]) -> Vec<Sentence> {
    let known: HashSet<String> = untested(before).into_iter().map(|it| it.words).collect();
    let mut new = untested(now);
    new.retain(|it| !known.contains(&it.words));
    new
}

fn git(arguments: &[&str]) -> Result<String, String> {
    let asked = Command::new("git")
        .current_dir(root())
        .args(arguments)
        .output()
        .expect("git runs");
    if asked.status.success() {
        Ok(String::from_utf8(asked.stdout).expect("text"))
    } else {
        Err(String::from_utf8_lossy(&asked.stderr).into_owned())
    }
}

/// The commit of main that this checkout goes on from. The hosted check has no `origin/main`. It
/// checks a branch out as merged, and the first parent of that merge is main.
fn base() -> String {
    git(&["merge-base", "HEAD", "origin/main"])
        .or_else(|_| git(&["rev-parse", "--verify", "HEAD^1"]))
        .expect("the history back to origin/main: fetch it")
        .trim()
        .to_owned()
}

#[test]
#[ignore = "compares with main: cargo test --locked --test sentences -- --ignored"]
fn every_new_sentence_stands_whole_in_a_test() {
    let is_rust = |path: &Path| path.extension().is_some_and(|it| it == "rs");
    let now: Vec<_> = files_of_the_repository(is_rust)
        .into_iter()
        .map(|path| (path.clone(), read(path)))
        .collect();
    let base = base();
    let listed = git(&["ls-tree", "-r", "-z", "--name-only", &base]).expect("the files of main");
    let before: Vec<_> = listed
        .split_terminator('\0')
        .filter(|path| is_rust(Path::new(path)))
        .map(|path| {
            let text = git(&["show", &format!("{base}:{path}")]).expect("a file of main");
            (path.into(), text)
        })
        .collect();

    let new = newly_untested(&before, &now);
    let lines = new
        .iter()
        .map(|Sentence { path, line, words }| format!("{}:{line}: {words}\n", path.display()));
    assert!(
        new.is_empty(),
        "no test holds these sentences whole, and at {base} that was not so. Compare what the \
         program shows with the whole sentence:\n{}",
        lines.collect::<String>()
    );
}

fn made_up(files: &[(&str, &str)]) -> Vec<(PathBuf, String)> {
    let files = files.iter();
    files
        .map(|(path, rust)| (path.into(), (*rust).to_owned()))
        .collect()
}

/// The sentences that are named when these files are the whole repository.
fn named(files: &[(&str, &str)]) -> Vec<String> {
    let named = untested(&made_up(files)).into_iter();
    named.map(|it| it.words).collect()
}

#[test]
fn a_sentence_that_no_test_holds_whole_is_named() {
    let program = "fn say() -> &'static str {\n    \"Nothing is sent to anybody.\"\n}";
    let piece = "fn it() { assert!(said.contains(\"Nothing is sent\")); }";
    let files = [("src/lib.rs", program), ("tests/it.rs", piece)];
    let expected = Sentence {
        path: "src/lib.rs".into(),
        line: 2,
        words: "Nothing is sent to anybody.".to_owned(),
    };
    assert_eq!(untested(&made_up(&files)), [expected]);
}

#[test]
fn a_sentence_that_a_test_holds_whole_is_not_named() {
    let program = r#"const SAID: &str = "Nothing is sent to anybody.";"#;
    let whole =
        "fn it() { assert_eq!(said, \"Ann: Nothing is \\\n        sent to anybody. Good.\"); }";
    assert!(named(&[("src/lib.rs", program), ("words/tests/words/it.rs", whole)]).is_empty());
}

#[test]
fn a_sentence_is_cut_where_a_value_is_put_in() {
    let program =
        r#"fn say() { format!("{name} takes the chips home, and {} are still to come.", 3) }"#;
    let one = r#"fn it() { "Ann takes the chips home, and two are still here." }"#;
    let files = [("src/lib.rs", program), ("tests/it.rs", one)];
    assert_eq!(named(&files), ["are still to come."]);
}

#[test]
fn a_label_of_two_words_is_named_and_of_one_is_not() {
    let program = r#"const LABELS: [&str; 3] = ["Leave", "+ 20", "Sit down"];"#;
    assert_eq!(named(&[("src/lib.rs", program)]), ["Sit down"]);
}

#[test]
fn bold_print_makes_no_difference() {
    let program = r#"fn say() { format!("You leave with *{} chips* tonight.", 3) }"#;
    let shown = r#"fn it() { "You leave with 3 chips tonight." }"#;
    assert!(named(&[("src/lib.rs", program), ("tests/it.rs", shown)]).is_empty());
}

#[test]
fn what_is_for_developers_is_not_named() {
    let program = r#"
        //! A comment of four words.
        #[doc = "An attribute of four words"]
        fn deal() {
            deck.expect("a deck of all cards");
            panic!("the deck has no cards");
            assert!(true, "the deck has all cards");
        }
    "#;
    assert_eq!(named(&[("src/lib.rs", program)]), [""; 0]);
}

#[test]
fn a_test_module_is_a_test_and_what_follows_it_is_not() {
    let program = r#"
        #[cfg(test)]
        mod tests {
            fn it() { assert_eq!(said, "Nothing is sent to anybody."); }
        }
        const SAID: [&str; 2] = ["Nothing is sent to anybody.", "Everything is sent to everybody."];
    "#;
    let files = [("src/lib.rs", program)];
    assert_eq!(named(&files), ["Everything is sent to everybody."]);
}

#[test]
fn a_test_module_in_files_of_its_own_is_a_test() {
    let program = r#"
        #[cfg(test)]
        mod played;
        mod shown;
    "#;
    let one = r#"const SAID: &str = "Nothing is sent to anybody.";"#;
    let other = r#"const SAID: &str = "Everything is sent to everybody.";"#;
    let shown = r#"const SAID: [&str; 3] = ["Nothing is sent to anybody.",
        "Everything is sent to everybody.", "Somebody is still to come."];"#;
    for (root, folder) in [
        ("window/src/lib.rs", "window/src"),
        ("src/hall.rs", "src/hall"),
    ] {
        let [file, inside, shown_in] =
            ["played.rs", "played/deep.rs", "shown.rs"].map(|it| format!("{folder}/{it}"));
        let files = [
            (root, program),
            (file.as_str(), one),
            (&inside, other),
            (&shown_in, shown),
        ];
        assert_eq!(named(&files), ["Somebody is still to come."], "{root}");
        let without_the_module = named(&files[1..]);
        assert_eq!(without_the_module.len(), 5, "{root}");
    }
}

#[test]
fn an_old_sentence_is_named_only_once_it_has_lost_its_test() {
    let old = r#"const SAID: [&str; 2] = ["Nothing is sent.", "Everybody is here."];"#;
    let both = r#"const SAID: [&str; 3] = ["Nothing is sent.", "Everybody is here.", "Sit down"];"#;
    let test = r#"fn it() { "Everybody is here." }"#;
    let before = made_up(&[("src/lib.rs", old), ("tests/it.rs", test)]);
    let named = |now: &[(&str, &str)]| {
        let named = newly_untested(&before, &made_up(now)).into_iter();
        named.map(|it| it.words).collect::<Vec<_>>()
    };
    // In another file, with a new one beside it.
    assert_eq!(
        named(&[("src/said.rs", both), ("tests/it.rs", test)]),
        ["Sit down"]
    );
    assert_eq!(named(&[("src/lib.rs", old)]), ["Everybody is here."]);
}

#[test]
fn the_scripted_dialogue_is_not_named() {
    let line = r#"const LINE: &str = "The lighthouse was cold today.";"#;
    assert_eq!(named(&[(DIALOGUE, line)]), [""; 0]);
}
