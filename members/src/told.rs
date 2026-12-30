//! What a member's session is told of its character, in two parts. The member's own part is the same
//! whoever else comes. The other is about those who are there tonight, and nobody else.
//!
//! `company.md` of a member has a part for each other member they can meet: how the two talk, and the
//! samples said to that one. Below the name of a matter stand the samples that come only with it.

use crate::{Character, Club, Matter};

/// The heading of the last part of a brief, which is for whoever writes the member and for no session.
const FOR_WHOEVER_WRITES: &str = "\n## For whoever writes ";

/// What comes before the part about each of the others.
const ALL_OF_THEM: &str = "\
    What the club knows, you all know. Nobody tells it as news. \
    What is open between two of you can come up in a line or not at all.";

impl Character {
    /// The member's own part, for whoever plays them and nobody else.
    ///
    /// The file folds what they keep to themselves shut, with a word to whoever will sit at the table
    /// with the member. The one who plays them is not meant by that, so here it is open and has a
    /// plain heading. What only concerns whoever writes them is left out.
    pub fn brief(&self) -> String {
        let written = self.brief.split_once(FOR_WHOEVER_WRITES);
        let brief = written.map_or(self.brief, |(theirs, _)| theirs);
        let folded = brief.split_once("<details>").and_then(|(before, it)| {
            let (_, part) = it.split_once("</summary>")?;
            let (part, after) = part.split_once("</details>")?;
            Some((before, part.trim(), after))
        });
        match folded {
            Some((before, part, after)) => {
                format!("{before}## What you keep to yourself\n\n{part}{after}")
            }
            None => brief.to_owned(),
        }
    }

    /// What the whole club knows of them: one sentence, with their trouble.
    pub fn known(&self) -> &'static str {
        self.known.trim()
    }
}

impl Club {
    /// What the member is told of these others, with the matter drawn for each shared past.
    pub fn company(&self, member: &Character, others: &[&Character], tonight: &[Matter]) -> String {
        let mut told = vec![ALL_OF_THEM.to_owned()];
        for part in member.company.split("\n## ").skip(1) {
            let (name, words) = part.split_once('\n').expect("words below the name");
            let Some(other) = others.iter().find(|it| it.name == name.trim()) else {
                continue;
            };
            let pair = self
                .pair(member.name, other.name)
                .expect("a pair who can meet");
            told.push(format!(
                "## {}\n\nYou have known {} {}.",
                other.name, other.name, pair.how_long
            ));
            let known = other.known();
            told.push(format!("**Known to the whole club.** {known}"));
            let matter = if let Some(past) = &pair.past {
                if let Some(settled) = past.settled() {
                    told.push(format!("**Long settled between them.** {settled}"));
                }
                tonight
                    .iter()
                    .find(|it| it.is_between(member.name, other.name))
            } else {
                told.push("Nothing is open between you.".to_owned());
                None
            };
            if let Some(it) = matter {
                told.push(format!("**Open between them.** {}", it.happened()));
                let own = it.to(member.name);
                told.push(format!("**To {}.** {own}", member.name));
            }
            let mut words = words.split("\n### ");
            told.extend(words.next().map(|it| it.trim().to_owned()));
            let waiting = words.filter_map(|it| it.split_once('\n'));
            let drawn = waiting.filter(|(of, _)| matter.is_some_and(|it| it.name == of.trim()));
            told.extend(drawn.map(|(_, samples)| samples.trim().to_owned()));
        }
        told.join("\n\n")
    }
}
