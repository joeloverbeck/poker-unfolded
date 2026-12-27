//! What the scripted members say. The lines were written for this and are nobody's voice.
//!
//! What a member says follows from what was done and said in public, and from chance. Their cards
//! have no part in it.

use std::collections::BTreeMap;

use poker_unfolded::{Action, Moment, Seat};
use running_evening::{Asks, Expression, Line, Question, Reply, Said, To};

use Expression::{
    Amused, Annoyed, AtEase, Bored, Flustered, Furious, Laughing, Sad, Sincere, Sly, Smug,
    Surprised, Worried,
};

/// Where the owner sits.
const OWNER: Seat = Seat::A;

/// Words and the face that goes with them. `{}` stands for the name of whoever they are said to.
type Written = (&'static str, Expression);

/// Where an evening from the hall stands until its first hand is dealt.
const BEFORE_THE_FIRST_HAND: Moment = Moment {
    hand: 1,
    position: 0,
};

/// One member's lines. They take the next one of a kind each time and begin again at the end. None
/// describes the owner's face, breathing or mood, says anything of folded cards or gives advice.
struct Lines {
    /// To the owner, once they have both sat down and nothing is dealt.
    greetings: [Written; 2],
    /// With an action that puts chips in.
    paying: [Written; 5],
    /// With a check or a fold.
    holding_back: [Written; 5],
    /// To another member, with any action.
    needling: [Written; 4],
    /// To the owner, with any action.
    to_you: [Written; 2],
    /// To whoever spoke to them.
    replies: [Written; 5],
    /// To the owner, who has said something.
    replies_to_you: [Written; 4],
    /// Once a hand is over.
    afterwards: [Written; 5],
}

/// When a line is said, and to whom.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    Greeting,
    Paying,
    HoldingBack,
    Needling,
    ToYou,
    Reply,
    ReplyToYou,
    Afterwards,
}

impl Kind {
    /// The members count how far they are in each of these.
    const ALL: [Kind; 8] = [
        Kind::Greeting,
        Kind::Paying,
        Kind::HoldingBack,
        Kind::Needling,
        Kind::ToYou,
        Kind::Reply,
        Kind::ReplyToYou,
        Kind::Afterwards,
    ];
}

impl Lines {
    fn of(&self, kind: Kind) -> &[Written] {
        match kind {
            Kind::Greeting => &self.greetings,
            Kind::Paying => &self.paying,
            Kind::HoldingBack => &self.holding_back,
            Kind::Needling => &self.needling,
            Kind::ToYou => &self.to_you,
            Kind::Reply => &self.replies,
            Kind::ReplyToYou => &self.replies_to_you,
            Kind::Afterwards => &self.afterwards,
        }
    }
}

const BRAM: Lines = Lines {
    greetings: [
        ("Evening, {}. Mind that chair, it has opinions.", Amused),
        ("There you are, {}. I was about to drink your tea.", AtEase),
    ],
    paying: [
        ("In for a penny. The pound can wait outside.", AtEase),
        (
            "My brother-in-law plays like this. He rents his house now.",
            Amused,
        ),
        ("There. That should wake somebody.", Sly),
        ("I had plans for those chips. They were bad plans.", Smug),
        ("My hand moved before I did.", Surprised),
    ],
    holding_back: [
        ("I'll sit here and look dangerous.", AtEase),
        (
            "I have a bad knee and a good memory. Both hurt when it rains.",
            Sincere,
        ),
        ("Wake me when it gets interesting.", Bored),
        ("I know when I'm not wanted.", Sad),
        ("Pretend I said something clever.", Amused),
    ],
    needling: [
        (
            "{}, you've looked at those three times. They won't change.",
            Sly,
        ),
        (
            "Is that your thinking face, {}, or did supper disagree with you?",
            Laughing,
        ),
        ("{}, whatever you're planning, plan it faster.", Bored),
        (
            "You still owe me a rowing boat, {}. I haven't forgotten.",
            Annoyed,
        ),
    ],
    to_you: [
        (
            "You didn't lend my brother-in-law any money, did you?",
            Worried,
        ),
        (
            "Is it always this warm in here, or is it only my chair?",
            Flustered,
        ),
    ],
    replies: [
        ("That's slander, {}. Nearly all of it.", Laughing),
        ("Say that again once I've won something.", Annoyed),
        (
            "{}, I've been insulted by better people in worse rooms.",
            Smug,
        ),
        (
            "I'll have you know I was asked to leave. That's not the same as thrown out.",
            Sincere,
        ),
        ("Fair.", Amused),
    ],
    replies_to_you: [
        (
            "I heard that, and I'm choosing to take it as a compliment.",
            Amused,
        ),
        ("Ask me after the next hand. I'll be richer or wiser.", Sly),
        ("You may be right. Don't tell the others.", Sincere),
        (
            "Me? I'm an open book. Somebody tore out the middle.",
            AtEase,
        ),
    ],
    afterwards: [
        ("Well, nobody died. We've had worse Thursdays.", AtEase),
        (
            "I once lost a rowing boat on a night like this. I didn't even own it. I spent the \
             summer explaining to a very patient man why his boat now lived on the other side of \
             the lake.",
            Sincere,
        ),
        (
            "Who dealt that? I'd like a word with their mother.",
            Furious,
        ),
        ("That went better in my head.", Sad),
        ("Same again, everybody?", AtEase),
    ],
};

const CALLA: Lines = Lines {
    greetings: [
        ("{}. Good. Now it is an evening.", Sincere),
        ("Sit, {}. The cards are cold, and so is the soup.", Smug),
    ],
    paying: [
        ("I was told there'd be a contest.", Smug),
        ("Curiosity. It has cost me more than this.", AtEase),
        ("I'll pay to see how the story ends.", Amused),
        ("Don't get up. This won't take long.", Sly),
        ("Oh. That's more than I meant, but never mind.", Surprised),
    ],
    holding_back: [
        ("I'm resting. It's a skill.", AtEase),
        ("No, thank you. I've eaten.", Bored),
        ("I would only be in the way.", Sincere),
        ("Go on without me. Leave a light on.", Sad),
        ("Patience is free, so I'm having some.", Smug),
    ],
    needling: [
        ("{}, your left eyebrow is telling everybody.", Sly),
        ("I can hear you counting, {}.", Amused),
        (
            "Breathe, {}. It's only money, and most of it is mine.",
            Smug,
        ),
        ("{}, does your sister know you're out this late?", Laughing),
    ],
    to_you: [
        (
            "Does that draught reach you too? The window never shuts.",
            Worried,
        ),
        (
            "I like your chair better than mine. I'm only saying.",
            Sincere,
        ),
    ],
    replies: [
        ("{}, that was almost charming.", Amused),
        (
            "I'll put it in my letters. They'll want to hear about you.",
            Sly,
        ),
        ("You say that as if I should stop.", Smug),
        (
            "No, {}. And no again, in case there's a second question.",
            Annoyed,
        ),
        ("Hm.", Bored),
    ],
    replies_to_you: [
        (
            "Now that's the first sensible thing anybody has said tonight.",
            Sincere,
        ),
        ("I'd answer that, but I would have to be honest.", Sly),
        ("That's kinder than this table deserves.", AtEase),
        (
            "Really? I had it down as Dorn's fault. Most things are.",
            Amused,
        ),
    ],
    afterwards: [
        ("I've seen shorter operas.", Bored),
        (
            "My aunt kept a parrot that could say \"I fold\" in four voices. She took it to every \
             game in town, until the night it raised a bishop and nobody would tell her what the \
             bishop had said back.",
            Laughing,
        ),
        ("I had a whole speech ready for that one.", Flustered),
        ("Somebody pour something. I don't mind what.", AtEase),
        ("If that was luck, I'd like its address.", Annoyed),
    ],
};

const DORN: Lines = Lines {
    greetings: [
        (
            "The tram stood still for half an hour, {}. I walked.",
            Annoyed,
        ),
        ("Evening, {}. Don't get up.", AtEase),
    ],
    paying: [
        ("Fine.", Annoyed),
        ("Somebody has to keep this honest.", Sincere),
        ("I've paid more for worse soup.", Bored),
        ("Count it if you like. I did.", Smug),
        ("I'm told I never do this. Now I have.", Sly),
    ],
    holding_back: [
        ("Pass the olives.", Bored),
        ("I'll keep the chair warm.", AtEase),
        ("At my age you choose your stairs.", Sincere),
        ("Hmph.", Annoyed),
        ("I've made my peace with it.", Sad),
    ],
    needling: [
        ("{}, you hum when you're worried. You're humming.", Amused),
        ("Take your time, {}. I'm only getting older.", Annoyed),
        ("{}, that hat isn't fooling anybody.", Smug),
        (
            "I can hear the wheels turning, {}. One of them needs oil.",
            Laughing,
        ),
    ],
    to_you: [
        ("If a grey cat comes by, don't feed it. It's working.", Sly),
        ("Good evening's work so far?", AtEase),
    ],
    replies: [
        ("I've been called that in three harbours, {}.", Smug),
        ("Talk's cheap. That's why there's so much of it.", Annoyed),
        ("{}, you're not wrong. You're only early.", AtEase),
        ("Did you practise that one?", Amused),
        ("No.", Bored),
    ],
    replies_to_you: [
        ("If you say so. I only came for the olives.", AtEase),
        ("That's a longer story than this evening has room for.", Sad),
        (
            "Careful. Talk like that and they'll make you treasurer.",
            Laughing,
        ),
        ("I'd think about that, if I were the sort who did.", Sly),
    ],
    afterwards: [
        ("That's that, then.", AtEase),
        (
            "I worked nights at a lighthouse for eleven years. Nobody bluffed me once. Nobody \
             spoke to me either, I grant you, but when the fog came down I always knew exactly \
             where I stood.",
            Sincere,
        ),
        ("I'd have done the same, and regretted it as much.", Sad),
        ("Whose glass is this? It isn't mine any more.", Surprised),
        ("Deal, before somebody starts a song.", Worried),
    ],
};

/// How far each member has come with each kind of line.
pub struct Talk {
    taken: BTreeMap<(Seat, Kind), usize>,
}

impl Default for Talk {
    fn default() -> Self {
        let members = [Seat::B, Seat::C, Seat::D].into_iter();
        let none = members.flat_map(|seat| Kind::ALL.map(|kind| ((seat, kind), 0)));
        Talk {
            taken: none.collect(),
        }
    }
}

impl Talk {
    /// What this member says as they answer, if anything. Nobody says anything as they take their
    /// seat, and their turn comes after that. The two chances are numbers below 100:
    /// whether they speak, and to whom.
    pub fn line(
        &mut self,
        question: &Question,
        reply: &Reply,
        chances: (u32, u32),
    ) -> Option<Line> {
        let (whether, whom) = chances;
        let members = &question.view.members;
        let spoken_to = question
            .said
            .iter()
            .rev()
            .find(|said| is_for(question, said));
        let arriving = question.view.moment == BEFORE_THE_FIRST_HAND;
        let speaks = match (spoken_to, question.asks) {
            (Some(said), _) if said.by == OWNER => 95,
            (Some(_), _) => 70,
            (None, Asks::Speak) if arriving => 90,
            (None, Asks::Speak) => 50,
            (None, _) => 25,
        };
        if whether >= speaks {
            return None;
        }
        // Between two members, so that the owner overhears something.
        let others = members.keys().copied();
        let others = others.filter(|seat| ![question.seat, OWNER].contains(seat));
        let others: Vec<Seat> = others.collect();
        let (kind, to) = match (spoken_to, question.asks, reply) {
            (Some(said), ..) if said.by == OWNER => (Kind::ReplyToYou, To::Member(OWNER)),
            (Some(said), ..) if others.contains(&said.by) => (Kind::Reply, To::Member(said.by)),
            (_, Asks::Speak, _) if arriving => (Kind::Greeting, To::Member(OWNER)),
            (_, Asks::Speak | Asks::BuyInOrLeave { .. }, _) => (Kind::Afterwards, To::Table),
            _ if whom < 45 && !others.is_empty() => {
                let other = others[whom as usize % others.len()];
                (Kind::Needling, To::Member(other))
            }
            _ if whom < 60 => (Kind::ToYou, To::Member(OWNER)),
            (.., Reply::Act(Action::Check | Action::Fold)) => (Kind::HoldingBack, To::Table),
            _ => (Kind::Paying, To::Table),
        };
        let (words, expression) = self.next(question.seat, kind)?;
        let name = match &to {
            To::Member(seat) => &members[seat].name[..],
            To::Table | To::Members(_) => "",
        };
        Some(Line {
            to,
            words: words.replace("{}", name),
            expression,
        })
    }

    fn next(&mut self, seat: Seat, kind: Kind) -> Option<Written> {
        let lines = match seat {
            Seat::A => return None,
            Seat::B => &BRAM,
            Seat::C => &CALLA,
            Seat::D => &DORN,
        };
        let written = lines.of(kind);
        let taken = self.taken.get_mut(&(seat, kind));
        let taken = taken.expect("every kind stands in Kind::ALL");
        *taken += 1;
        Some(written[(*taken - 1) % written.len()])
    }
}

/// Whether somebody else said this to the member who is asked. What the owner says to nobody in
/// particular is for whoever is asked to speak then.
fn is_for(question: &Question, said: &Said) -> bool {
    match &said.to {
        To::Table => said.by == OWNER && question.asks == Asks::Speak,
        to => to.includes(question.seat),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use running_evening::{LETTERS, LONGEST_LINE, LONGEST_NAME};

    /// Issue #88: "A line is at most 200 characters, in letters the window's typeface can draw,
    /// with no email address in it." One that is not would be refused together with its action.
    ///
    /// This reads the lines themselves, because no evening is sure to come to every one of them.
    #[test]
    fn every_line_can_be_said() {
        let all_of = |lines: Lines| Kind::ALL.map(|kind| lines.of(kind)).concat();
        let written = [BRAM, CALLA, DORN].map(all_of);
        for (words, _) in written.concat() {
            // The longest name that anybody can have.
            let said = words.replace("{}", &"N".repeat(LONGEST_NAME));
            assert!(said.chars().count() <= LONGEST_LINE, "{said}");
            let drawn = |it: char| LETTERS.iter().any(|(from, to)| (*from..=*to).contains(&it));
            assert!(said.chars().all(drawn) && !said.contains('@'), "{said}");
        }
    }
}
