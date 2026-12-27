//! The two tools of a member's session, and how what comes back through them becomes an answer.
//!
//! Both calls can stay open. `wait_for_question` gives the question that is open, or waits for the
//! next. `answer` hands an answer in, and then waits for the next question in its turn. So a question
//! costs a session one turn of its model, and to wait costs none.

use std::collections::BTreeMap;

use poker_unfolded::{Action, BetweenHands, Seat};
use poker_words as say;
use running_evening::{Afterwards, Expression, LONGEST_LINE, Line, Reply, To};
use serde_json::{Value, json};
use unfolded_tool_server::Tool;

pub const WAIT: &str = "wait_for_question";
pub const ANSWER: &str = "answer";

/// The names of the tools, which every member's session has.
pub const NAMES: [&str; 2] = [WAIT, ANSWER];

/// What an answer can do, by the word for it.
const ACTIONS: [&str; 9] = [
    "take your seat",
    "check",
    "bet",
    "call",
    "raise",
    "fold",
    "buy in",
    "go home",
    "speak",
];

pub const AFTER_THE_HAND: [(&str, Afterwards); 3] = [
    ("stay", Afterwards::Stay),
    ("top up", Afterwards::TopUp),
    ("go home", Afterwards::Leave),
];

/// Whom a line is said to that is for nobody in particular.
const EVERYBODY: &str = "everybody";

/// The tools for a member who can put on these faces.
pub fn offered(faces: &[String]) -> Vec<Tool> {
    let after_the_hand = AFTER_THE_HAND.map(|(word, _)| word);
    let nothing = json!({"type": "object", "properties": {}, "additionalProperties": false});
    let answer = json!({
        "type": "object",
        "properties": {
            "question": {
                "type": "integer",
                "description": "The number of the question that you answer."
            },
            "action": {
                "type": "string",
                "enum": ACTIONS,
                "description": "What you do. The question says which of these it takes. To say \
                                something and do nothing else, or to stay silent, it is \"speak\"."
            },
            "total": {
                "type": "integer",
                "description": "Only for a bet or a raise: what you will have in for this betting \
                                round altogether, and not what you add."
            },
            "say": {
                "type": "string",
                "maxLength": LONGEST_LINE,
                "description": format!(
                    "What you say aloud, if anything, in at most {LONGEST_LINE} characters. \
                     Everybody at the table hears it. Leave it out to say nothing."
                )
            },
            "to": {
                "type": "string",
                "description": format!(
                    "Whom you say it to: their name, or \"{EVERYBODY}\"."
                )
            },
            "face": {
                "type": "string",
                "enum": faces,
                "description": "The face that you put on as you say it. Everybody sees it."
            },
            "after_the_hand": {
                "type": "string",
                "enum": after_the_hand,
                "description": "What you do once this hand is over, if you want to change it. It \
                                holds until you say something else, and until then you stay. \
                                Nobody is told before."
            }
        },
        "required": ["question", "action"],
        "additionalProperties": false
    });
    let tool = |name: &str, description: &str, arguments: Value| Tool {
        name: name.to_owned(),
        description: description.to_owned(),
        arguments,
        held: true,
    };
    vec![
        tool(
            WAIT,
            "Gives you the question that is open for you, or waits until the table has the next one. \
             It can take a long time, and there is nothing to do meanwhile.",
            nothing,
        ),
        tool(
            ANSWER,
            "Answers a question. If the answer does not count, you are told why. If it does, the \
             call stays open and gives you the next question, however long that takes.",
            answer,
        ),
    ]
}

/// What a session has answered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Given {
    pub question: u32,
    pub reply: Reply,
    pub line: Option<Line>,
    pub afterwards: Option<Afterwards>,
}

/// Reads an answer of somebody who can put on these `faces`, at a table where everybody has one of
/// these `names`. Otherwise it says what is wrong with it.
pub fn read(
    arguments: &Value,
    names: &BTreeMap<Seat, String>,
    faces: &[Expression],
) -> Result<Given, String> {
    let question = question(arguments);
    Ok(Given {
        question: question.ok_or("Give the number of the question that you answer.")?,
        reply: reply(arguments)?,
        line: line(arguments, names, faces)?,
        afterwards: match text(arguments, "after_the_hand") {
            None => None,
            Some(word) => {
                let known = AFTER_THE_HAND.iter().find(|(it, _)| *it == word);
                let (_, means) = known.ok_or("After the hand you can stay, top up or go home.")?;
                Some(*means)
            }
        },
    })
}

/// The number of the question that is answered.
pub fn question(arguments: &Value) -> Option<u32> {
    u32::try_from(arguments["question"].as_u64()?).ok()
}

/// The words that stand there, or nothing where there are none.
fn text<'a>(arguments: &'a Value, name: &str) -> Option<&'a str> {
    let text = arguments[name].as_str()?.trim();
    (!text.is_empty()).then_some(text)
}

fn reply(arguments: &Value) -> Result<Reply, String> {
    let total = || {
        let total = arguments["total"].as_u64();
        let total = total.and_then(|it| u32::try_from(it).ok());
        total.ok_or("A bet or a raise needs its total, as a whole number of chips.")
    };
    Ok(match text(arguments, "action") {
        Some("take your seat") => Reply::TakeSeat,
        Some("check") => Reply::Act(Action::Check),
        Some("bet") => Reply::Act(Action::Bet { to: total()? }),
        Some("call") => Reply::Act(Action::Call),
        Some("raise") => Reply::Act(Action::Raise { to: total()? }),
        Some("fold") => Reply::Act(Action::Fold),
        Some("buy in") => Reply::BetweenHands(BetweenHands::Rebuy),
        Some("go home") => Reply::BetweenHands(BetweenHands::Leave),
        Some("speak") => Reply::Speak,
        _ => {
            return Err(format!(
                "The action is one of these: {}.",
                ACTIONS.join(", ")
            ));
        }
    })
}

fn line(
    arguments: &Value,
    names: &BTreeMap<Seat, String>,
    faces: &[Expression],
) -> Result<Option<Line>, String> {
    let Some(words) = text(arguments, "say") else {
        return Ok(None);
    };
    let expression = match text(arguments, "face") {
        None => Expression::AtEase,
        Some(face) => {
            let known = faces.iter().find(|it| say::face(**it) == face);
            *known.ok_or("You have no such face.")?
        }
    };
    Ok(Some(Line {
        to: listener(text(arguments, "to"), names)?,
        words: words.to_owned(),
        expression,
    }))
}

fn listener(to: Option<&str>, names: &BTreeMap<Seat, String>) -> Result<To, String> {
    let Some(to) = to.filter(|it| !it.eq_ignore_ascii_case(EVERYBODY)) else {
        return Ok(To::Table);
    };
    let called = to.to_lowercase();
    let mut meant = names
        .iter()
        .filter(|(_, name)| name.to_lowercase() == called);
    match (meant.next(), meant.next()) {
        (Some((seat, _)), None) => Ok(To::Member(*seat)),
        (Some(_), Some(_)) => Err(format!(
            "Two people here are called {to}. Say it to {EVERYBODY}, and let your words tell whom \
             you mean."
        )),
        (None, _) => Err(format!("Nobody here is called {to}.")),
    }
}
