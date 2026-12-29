//! What a member's session is told of its character, in two parts. The member's own part is the same
//! whoever else comes. The other is about those who are there tonight, and nobody else.
//!
//! `company.md` of a member has a part for each other member they can meet: how the two talk, and the
//! samples said to that one. Below the name of a matter stand the samples that come only with it. A
//! part with two names has the samples that need both.

use crate::Character;
use crate::pasts::{Matter, past};

/// The heading of the last part of a brief, which is for whoever writes the member and for no session.
const FOR_WHOEVER_WRITES: &str = "\n## For whoever writes ";

/// What comes before the part about each of the others.
const ALL_OF_THEM: &str = "\
    You have known these members for years. Their troubles are old stories to you, as yours is to \
    them, and nobody tells one as news. What is open between two of you can come up in a line or not at \
    all.";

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

    /// What the member is told of these others, who are there tonight. `tonight` has the matter that
    /// was drawn for each pair.
    pub fn company(&self, others: &[&Character], tonight: &[Matter]) -> String {
        let mut told = vec![ALL_OF_THEM.to_owned()];
        for part in self.company.split("\n## ").skip(1) {
            let (heading, words) = part.split_once('\n').expect("words below the names");
            let about: Vec<&str> = heading.trim().split(" and ").collect();
            let who = |name: &&str| others.iter().find(|it| it.name == *name);
            let Some(there) = about.iter().map(who).collect::<Option<Vec<_>>>() else {
                continue;
            };
            told.push(format!("## {}", heading.trim()));
            let theirs = |it: &&Matter| about.iter().any(|name| it.is_between(self.name, name));
            let matters: Vec<&Matter> = tonight.iter().filter(theirs).collect();
            if let [other] = there[..] {
                let known = other.known();
                told.push(format!("**Long known to the whole club.** {known}"));
                let settled = past(self.name, other.name).and_then(|it| it.settled());
                told.extend(settled.map(|it| format!("**Long settled between them.** {it}")));
                for it in &matters {
                    told.push(format!("**Open between them.** {}", it.happened()));
                    let own = it.to(self.name);
                    told.push(format!("**To {}.** {own}", self.name));
                }
            }
            let mut words = words.split("\n### ");
            told.extend(words.next().map(|it| it.trim().to_owned()));
            let waiting = words.filter_map(|it| it.split_once('\n'));
            let drawn = waiting.filter(|(name, _)| matters.iter().any(|it| it.name == name.trim()));
            told.extend(drawn.map(|(_, samples)| samples.trim().to_owned()));
        }
        told.join("\n\n")
    }
}
