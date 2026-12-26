//! A sentence that a branch adds to the program stands whole in a test. The owner reads these
//! sentences and decides by them, and a test that looks for a piece of one passes when the rest
//! says the opposite. `scripts/check` runs the comparison with main:
//! `cargo test --locked --test sentences -- --ignored`. It is ignored otherwise, or it would catch
//! every fault that is planted in a sentence, also one that no other test sees.
//!
//! It reads string literals, and cuts each where a value is put in. What it cannot see is left to
//! the reviewer: a single word, alone or beside a value, a sentence that the program joins from
//! pieces, and whether the test that holds a sentence compares it with anything.

mod files;

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::Command;

use files::{files_of_the_repository, read, root};
use proc_macro2::{Delimiter, TokenStream, TokenTree};

/// What the scripted members say at the table. No test holds it, on purpose: any other line would
/// do as well.
const DIALOGUE: &str = "scripted-members/src/lines.rs";

/// This file. The sentences in it are made up, and compared with nothing that the program shows.
const ITSELF: &str = "tests/sentences.rs";

/// What these macros say is for whoever repairs the program, and what goes into the log as well.
const MACROS_FOR_DEVELOPERS: [&str; 15] = [
    "assert",
    "assert_eq",
    "assert_ne",
    "debug_assert",
    "debug_assert_eq",
    "debug_assert_ne",
    "panic",
    "todo",
    "unimplemented",
    "unreachable",
    "error",
    "warn",
    "info",
    "debug",
    "trace",
];

const CALLS_FOR_DEVELOPERS: [&str; 2] = ["expect", "expect_err"];

/// A Rust file, by its path in the repository.
struct File {
    path: PathBuf,
    rust: String,
}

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

struct Literal {
    reader: For,
    line: usize,
    text: String,
}

/// The string literals of one file.
#[derive(Default)]
struct Literals {
    all: Vec<Literal>,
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
                    let for_developers = if is(before(1), '!') {
                        is_ident(before(2), &MACROS_FOR_DEVELOPERS)
                    } else {
                        is_ident(before(1), &CALLS_FOR_DEVELOPERS)
                    };
                    let reader = match reader {
                        _ if for_tests => For::Tests,
                        For::Owner if for_developers => For::Developers,
                        reader => reader,
                    };
                    self.read(group.stream(), reader);
                    for_tests &= group.delimiter() != Delimiter::Brace;
                }
                TokenTree::Punct(mark) if mark.as_char() == ';' => for_tests = false,
                TokenTree::Ident(name) if for_tests && is_ident(before(1), &["mod"]) => {
                    self.test_modules.push(name.to_string());
                }
                TokenTree::Literal(literal) => {
                    if let syn::Lit::Str(text) = syn::Lit::new(literal.clone()) {
                        let reader = if for_tests { For::Tests } else { reader };
                        self.all.push(Literal {
                            reader,
                            line: literal.span().start().line,
                            text: text.value(),
                        });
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

fn is_ident(token: Option<&TokenTree>, names: &[&str]) -> bool {
    matches!(token, Some(TokenTree::Ident(it)) if names.iter().any(|name| it == name))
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
/// the Rust of the repository.
fn untested(files: &[File]) -> Vec<Sentence> {
    let read: Vec<(&PathBuf, Literals)> = files
        .iter()
        .filter(|it| it.path != Path::new(ITSELF))
        .map(|File { path, rust }| (path, Literals::of(path, rust)))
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
        // The examples are for developers.
        let is_shown = !path.starts_with("examples") && path != Path::new(DIALOGUE);
        for Literal { reader, line, text } in literals.all {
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
fn newly_untested(before: &[File], now: &[File]) -> Vec<Sentence> {
    let known: HashSet<String> = untested(before).into_iter().map(|it| it.words).collect();
    let mut new = untested(now);
    new.retain(|it| !known.contains(&it.words));
    new
}

/// What Git says in `folder`. Git sets `GIT_DIR` and its like for a hook, and they would lead to
/// another repository than the one there.
fn git(folder: &Path, arguments: &[&str]) -> Result<String, String> {
    let mut asked = Command::new("git");
    for (name, _) in std::env::vars_os() {
        if name.to_string_lossy().starts_with("GIT_") {
            asked.env_remove(name);
        }
    }
    let asked = asked.current_dir(folder).args(arguments).output();
    let asked = asked.expect("git runs");
    if asked.status.success() {
        Ok(String::from_utf8(asked.stdout).expect("text"))
    } else {
        Err(String::from_utf8_lossy(&asked.stderr).into_owned())
    }
}

/// The commit of main that the checkout in `folder` goes on from. That is where its branch left
/// `origin/main`, and on main itself the commit before. For a pull request the hosted check has no
/// `origin/main`. It checks out the merge of the two, and no branch. The first parent is main.
fn base(folder: &Path) -> Result<String, String> {
    let commit = |arguments: &[&str]| Ok(git(folder, arguments)?.trim().to_owned());
    let base = if git(folder, &["rev-parse", "--verify", "origin/main"]).is_ok() {
        commit(&["merge-base", "HEAD", "origin/main"])
    } else if let Ok(branch) = commit(&["symbolic-ref", "--quiet", "HEAD"]) {
        Err(format!("there is no origin/main beside {branch}"))
    } else {
        git(folder, &["rev-parse", "--verify", "HEAD^2"])
            .and_then(|_| commit(&["rev-parse", "HEAD^1"]))
    };
    let base = if base == commit(&["rev-parse", "HEAD"]) {
        commit(&["rev-parse", "--verify", "HEAD^1"])
    } else {
        base
    };
    base.map_err(|error| format!("what is new cannot be told: fetch origin/main whole\n{error}"))
}

#[test]
#[ignore = "compares with main: cargo test --locked --test sentences -- --ignored"]
fn every_new_sentence_stands_whole_in_a_test() {
    let is_rust = |path: &Path| path.extension().is_some_and(|it| it == "rs");
    let now: Vec<_> = files_of_the_repository(is_rust)
        .into_iter()
        .map(|path| File {
            rust: read(&path),
            path,
        })
        .collect();
    let base = base(root()).unwrap_or_else(|error| panic!("{error}"));
    let listed = git(root(), &["ls-tree", "-r", "-z", "--name-only", &base]);
    let listed = listed.expect("the files of main");
    let before: Vec<_> = listed
        .split_terminator('\0')
        .filter(|path| is_rust(Path::new(path)))
        .map(|path| File {
            rust: git(root(), &["show", &format!("{base}:{path}")]).expect("a file of main"),
            path: path.into(),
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

fn made_up(files: &[(&str, &str)]) -> Vec<File> {
    let made_up = |(path, rust): &(&str, &str)| File {
        path: path.into(),
        rust: (*rust).to_owned(),
    };
    files.iter().map(made_up).collect()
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
fn what_is_made_up_here_holds_no_sentence() {
    let files = [("src/lib.rs", SAID), ("tests/sentences.rs", SAID)];
    assert_eq!(named(&files), ["Nothing is sent to anybody."]);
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
        fn deal() {}
    "#;
    assert_eq!(named(&[("src/lib.rs", program)]), [""; 0]);
    assert_eq!(named(&[("examples/deal.rs", SAID)]), [""; 0]);
    for call in ["deck.expect", "deck.expect_err"] {
        let program = format!("fn deal() {{ {call}(\"a deck of cards\"); }}");
        assert_eq!(named(&[("src/lib.rs", &program)]), [""; 0], "{call}");
    }
    let macros = "assert assert_eq assert_ne debug_assert debug_assert_eq debug_assert_ne panic todo \
                  unimplemented unreachable error warn info debug trace";
    for name in macros.split(' ') {
        let program = format!("fn deal() {{ {name}!(deck, \"a deck of cards\"); }}");
        assert_eq!(named(&[("src/lib.rs", &program)]), [""; 0], "{name}");
        // A function of that name can speak to the owner.
        let program = program.replace('!', "");
        assert_eq!(
            named(&[("src/lib.rs", &program)]),
            ["a deck of cards"],
            "{name}"
        );
    }
}

const SAID: &str = r#"const SAID: &str = "Nothing is sent to anybody.";"#;

#[test]
fn only_what_stands_under_cfg_test_is_a_test_whatever_else_stands_there() {
    let other = format!("#[allow(unused)]\n{SAID}");
    let words = ["Nothing is sent to anybody."];
    assert_eq!(named(&[("src/lib.rs", &other)]), words);
    let both = format!("#[cfg(test)]\n{other}");
    assert_eq!(
        named(&[("src/lib.rs", &both), ("src/said.rs", SAID)]),
        [""; 0]
    );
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

/// A made-up repository, which is gone at the end of its test.
struct Repository(PathBuf);

impl Repository {
    /// "one" and then "two" on main, and "three" and then "four" on a branch that left at "two".
    fn new(name: &str) -> Self {
        let name = format!("{name}-{}", std::process::id());
        let made = Self(Path::new(env!("CARGO_TARGET_TMPDIR")).join(name));
        std::fs::create_dir_all(&made.0).expect("a folder");
        made.git("init -q -b main");
        made.commit(&["one", "two"]);
        made.git("update-ref refs/remotes/origin/main main");
        made.git("checkout -q -b branch");
        made.commit(&["three", "four"]);
        made
    }

    fn git(&self, arguments: &str) -> String {
        let me = "-c user.name=it -c user.email=it@example.com -c commit.gpgsign=false ";
        let arguments = me.to_owned() + arguments;
        git(&self.0, &arguments.split(' ').collect::<Vec<_>>()).expect("git does it")
    }

    fn commit(&self, names: &[&str]) {
        for name in names {
            self.git(&format!("commit -q --allow-empty -m {name}"));
        }
    }

    /// The name of the commit that this checkout is compared with.
    fn base(&self) -> Result<String, String> {
        let base = base(&self.0)?;
        Ok(self
            .git(&format!("log -1 --format=%s {base}"))
            .trim()
            .to_owned())
    }
}

impl Drop for Repository {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).expect("the folder goes");
    }
}

#[test]
fn a_repository_that_the_environment_names_is_left_alone() {
    let other = Repository::new("other");
    let before = other.git("for-each-ref");
    let again = Command::new(std::env::current_exe().expect("this test"))
        .args(["--exact", "main_is_compared_with_the_commit_before"])
        .env("GIT_DIR", other.0.join(".git"))
        .output()
        .expect("the test runs");
    assert_eq!(other.git("for-each-ref"), before);
    let said = String::from_utf8_lossy(&again.stdout);
    assert!(
        said.contains("1 passed"),
        "the other test did not pass:\n{said}"
    );
}

#[test]
fn a_branch_is_compared_with_the_commit_of_main_that_it_left() {
    assert_eq!(Repository::new("branch").base().as_deref(), Ok("two"));
}

#[test]
fn main_is_compared_with_the_commit_before() {
    let made = Repository::new("main");
    made.git("checkout -q main");
    assert_eq!(made.base().as_deref(), Ok("one"));
}

#[test]
fn a_hosted_pull_request_is_compared_with_the_main_that_it_is_merged_into() {
    let made = Repository::new("hosted");
    made.git("checkout -q --detach main");
    made.commit(&["five"]);
    made.git("merge -q --no-ff -m merged branch");
    made.git("update-ref -d refs/remotes/origin/main");
    assert_eq!(made.base().as_deref(), Ok("five"));
}

#[test]
fn a_checkout_that_cannot_tell_what_is_new_says_so() {
    let without_main = Repository::new("without-main");
    without_main.git("update-ref -d refs/remotes/origin/main");
    let merged = Repository::new("merged");
    merged.git("checkout -q main");
    merged.commit(&["five"]);
    merged.git("checkout -q branch");
    merged.git("merge -q --no-ff -m merged main");
    merged.git("update-ref -d refs/remotes/origin/main");
    let detached = Repository::new("detached");
    detached.git("update-ref -d refs/remotes/origin/main");
    detached.git("checkout -q --detach");
    let whole = Repository::new("whole");
    let shallow = whole.0.join("shallow");
    // Deep enough for a commit before, and not for where the branch left.
    whole.git("clone -q --no-local --depth 2 --no-single-branch . shallow");
    for folder in [&without_main.0, &merged.0, &detached.0, &shallow] {
        let error = base(folder).expect_err("no commit to compare with");
        assert!(error.contains("fetch origin/main"), "{folder:?}: {error}");
    }
}

#[test]
fn the_scripted_dialogue_is_not_named() {
    let line = r#"const LINE: &str = "The lighthouse was cold today.";"#;
    assert_eq!(named(&[(DIALOGUE, line)]), [""; 0]);
}
