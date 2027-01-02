//! What is said at the table.

use std::collections::BTreeMap;

use poker_unfolded::{Moment, Seat};

/// The most characters that a line may have.
pub const LONGEST_LINE: usize = 200;

/// What a member says with an answer. Everybody at the table hears it, and it is speech and
/// nothing else: no word of it reaches the game.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub to: To,
    pub words: String,
    pub expression: Expression,
}

/// Whom a line is said to. Another member may answer it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum To {
    /// Everybody, or nobody in particular.
    Table,
    Member(Seat),
    /// Several members, in the order in which they were named.
    Members(Vec<Seat>),
}

impl To {
    /// Whom a line is said to for these seats: the table for none, one member for one, and
    /// several for more.
    pub(crate) fn for_seats(seats: &[Seat]) -> Self {
        match seats {
            [] => To::Table,
            [only] => To::Member(*only),
            several => To::Members(several.to_vec()),
        }
    }

    /// The seats this line is said to, in order. Empty when said to the table.
    pub fn seats(&self) -> &[Seat] {
        match self {
            To::Table => &[],
            To::Member(one) => std::slice::from_ref(one),
            To::Members(several) => several,
        }
    }

    /// Whether this line is said to `seat`.
    pub fn includes(&self, seat: Seat) -> bool {
        self.seats().contains(&seat)
    }
}

/// What a member's face shows, with a line or while none of theirs is on show. They choose it as
/// they choose their words, so it can deceive as well as these can.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Expression {
    AtEase,
    Amused,
    Laughing,
    Smug,
    Sly,
    Surprised,
    Worried,
    Annoyed,
    Furious,
    Sad,
    Flustered,
    Bored,
    Sincere,
    // Quiet ones that somebody can wear for minutes. A member has them once their pictures are
    // there.
    FaintSmile,
    Touched,
    Downcast,
    Daring,
    Impressed,
    Curious,
    // Each of these belongs to one member alone.
    MortallyWounded,
    StruckByInspiration,
    Examining,
    FlatStare,
    SalesmansRegret,
    LittleBow,
    TakingAim,
    FarAway,
    Coveting,
    Outbid,
    EyesOnTheExits,
    BothEarsUp,
    LickingThePencil,
    DelightedOutrage,
    OverTheRimOfHerMug,
    GentleNo,
}

impl Expression {
    /// The ones that everybody has, unless they are said to have others.
    pub const EVERYBODYS: [Expression; 13] = [
        Expression::AtEase,
        Expression::Amused,
        Expression::Laughing,
        Expression::Smug,
        Expression::Sly,
        Expression::Surprised,
        Expression::Worried,
        Expression::Annoyed,
        Expression::Furious,
        Expression::Sad,
        Expression::Flustered,
        Expression::Bored,
        Expression::Sincere,
    ];

    /// Those among them that make sense only with words.
    const ONLY_WITH_A_LINE: [Expression; 3] = [
        Expression::Laughing,
        Expression::Surprised,
        Expression::Sincere,
    ];
}

/// The expressions that one member has. Each can go with a line of theirs, and most of them can
/// also stand while no line is on show.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Expressions {
    /// Whether each of them can stand.
    can_stand: BTreeMap<Expression, bool>,
}

impl Expressions {
    /// At ease, which everybody has, and these. Of the ones that everybody has it is known which
    /// cannot stand, and `only_with_a_line` names those among the rest.
    pub fn new(
        these: impl IntoIterator<Item = Expression>,
        only_with_a_line: &[Expression],
    ) -> Self {
        let can_stand =
            |it| !Expression::ONLY_WITH_A_LINE.contains(&it) && !only_with_a_line.contains(&it);
        let all = these.into_iter().chain([Expression::AtEase]);
        Expressions {
            can_stand: all.map(|it| (it, can_stand(it))).collect(),
        }
    }

    /// All of them.
    pub fn all(&self) -> impl Iterator<Item = Expression> {
        self.can_stand.keys().copied()
    }

    /// Those that can stand.
    pub fn standing(&self) -> impl Iterator<Item = Expression> {
        let can_stand = self.can_stand.iter().filter(|(_, can)| **can);
        can_stand.map(|(&it, _)| it)
    }

    /// Whether this one can go with a line of theirs.
    pub(crate) fn can_go_with_a_line(&self, it: Expression) -> Result<(), Unsayable> {
        match self.can_stand.contains_key(&it) {
            true => Ok(()),
            false => Err(Unsayable::NotTheirFace(it)),
        }
    }

    /// Whether this one can stand.
    pub(crate) fn can_wear(&self, it: Expression) -> Result<(), Unwearable> {
        match self.can_stand.get(&it) {
            Some(true) => Ok(()),
            Some(false) => Err(Unwearable::OnlyWithALine(it)),
            None => Err(Unwearable::NotTheirFace(it)),
        }
    }
}

impl Default for Expressions {
    /// Those that everybody has.
    fn default() -> Self {
        Self::new(Expression::EVERYBODYS, &[])
    }
}

/// Why a member cannot wear an expression from their answer on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unwearable {
    /// They do not have it.
    NotTheirFace(Expression),
    /// It makes sense only with words, so it ends with its line.
    OnlyWithALine(Expression),
}

/// What a member's face shows to everybody at the table. It follows from what is public there and
/// from what they choose, and the club never derives it from a card.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Face {
    /// The one that they chose for their line on show, and otherwise their standing one.
    With(Expression),
    /// While a question to them is open, and until what they answered comes on show.
    Thinking,
    /// Once they have stopped answering it.
    DozedOff,
}

impl Face {
    pub const AT_EASE: Face = Face::With(Expression::AtEase);
}

/// One line as it was heard.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Said {
    /// Its number in the evening, counted from 1.
    pub number: u32,
    /// What was on show when it was said. A line that came with an action belongs to the moment
    /// after it.
    pub at: Moment,
    /// Whether it came with something that its speaker did, which is the public event that led to
    /// that moment. Any other line was said by itself while the moment was on show.
    pub with_action: bool,
    pub by: Seat,
    pub to: To,
    pub words: String,
    /// The owner's own lines carry none.
    pub expression: Option<Expression>,
}

/// How many lines from members may follow the one that begins an exchange, before play goes on.
const MORE_LINES: u32 = 2;

/// How many lines the members may say after a hand.
const LINES_AFTER_A_HAND: u32 = 4;

/// What the talk is part of. That decides how much of it there is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Part {
    /// The hand being played.
    #[default]
    Hand,
    /// The time in which everybody takes their seat. Whoever sat down keeps their chance until they
    /// have had it. After that it goes on as in the hand being played.
    Arriving,
    /// The time after a hand, which has a most of its own.
    AfterAHand,
}

/// What the floor needs from the evening when the owner speaks.
pub(crate) struct OwnerLine<'a> {
    pub(crate) you: Seat,
    pub(crate) replies: Replies,
    /// Whoever said the line currently on show waiting to be read, if any.
    pub(crate) unread_by: Option<Seat>,
    /// Everything said before this new line.
    pub(crate) said: &'a [Said],
    /// Other seated members who are awake and not dozing, clockwise after the owner.
    pub(crate) available: &'a [Seat],
    /// Whether a member's line is already on its way to come on show.
    pub(crate) coming: bool,
}

/// Tracks who was asked first (or is next to be asked) after the owner's latest line, while that
/// line remains the latest at the table.
#[derive(Debug)]
enum AfterOwner {
    /// Nobody from that line has been asked yet; these seats were picked for it, in order.
    Pending(Vec<Seat>),
    /// This member was asked first after that line.
    Asked(Seat),
}

/// Why a member has a chance to answer, apart from the turn everybody gets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Invitation {
    /// Somebody spoke directly to this member.
    SpokenTo,
    /// An unnamed line by this speaker may be meant for this member.
    MayBeFrom(Seat),
    /// This speaker mentioned the member in a line said to somebody else.
    MentionedBy(Seat),
    /// An unnamed line fell to the member who has been silent longest.
    SilentLongest,
}

/// One member in line to answer what was said.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Listener {
    seat: Seat,
    why: Invitation,
    /// Whether the open question is giving them this chance right now.
    asked: bool,
}

/// One member's arrival or after-a-hand chance to speak.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Chance {
    seat: Seat,
    /// Whether the open question is giving them this chance right now.
    asked: bool,
}

/// The open question's place on the floor, while it waits for an answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Asking {
    seat: Seat,
    why: Option<Invitation>,
}

/// Chances to speak that expire when play resumes or an exchange reaches its limit.
#[derive(Debug, Default)]
struct Exchange {
    /// How many lines from members may still follow.
    more: u32,
    /// Whoever can still answer a line. The first comes next.
    listeners: Vec<Listener>,
    /// After a hand and on arriving, whoever still has the chance that everybody gets, in their
    /// order.
    chances: Vec<Chance>,
    part: Part,
    /// What the open question is doing on the floor, while it is open.
    asking: Option<Asking>,
}

/// Who may say something next, and how much more is said before play goes on.
#[derive(Debug, Default)]
pub(crate) struct Floor {
    exchange: Exchange,
    /// Kept separate from `exchange` so it survives when play resumes or a new hand starts.
    after_owner: Option<AfterOwner>,
}

impl Floor {
    /// Somebody has taken their seat, and gets their chance after whoever sat down before.
    pub(crate) fn takes_a_seat(&mut self, seat: Seat) {
        self.exchange.part = Part::Arriving;
        self.exchange.chances.push(Chance { seat, asked: false });
    }

    /// A member said something with their action or as they arrived, which begins an exchange.
    pub(crate) fn begins(&mut self, by: Seat, replies: Replies) {
        debug_assert!(self.exchange.asking.is_none());
        self.after_owner = None;
        self.exchange.more = MORE_LINES;
        self.wait(by, replies);
    }

    /// A hand is over, and everybody gets their chance in this order.
    pub(crate) fn opens_after_a_hand(&mut self, order: Vec<Seat>) {
        debug_assert!(self.exchange.asking.is_none());
        self.exchange.more = LINES_AFTER_A_HAND;
        self.exchange.chances = order
            .into_iter()
            .map(|seat| Chance { seat, asked: false })
            .collect();
        self.exchange.part = Part::AfterAHand;
    }

    /// A member said something that follows from what was said before, or after the hand.
    pub(crate) fn follows(&mut self, by: Seat, replies: Replies) {
        debug_assert!(self.exchange.asking.is_none());
        self.after_owner = None;
        self.exchange.more = self.exchange.more.saturating_sub(1);
        match (self.exchange.more, self.exchange.part) {
            // Whoever has just sat down keeps the chance that they still have.
            (0, Part::Arriving) => self.exchange.listeners.clear(),
            (0, _) => self.closes(),
            _ => self.wait(by, replies),
        }
    }

    /// The owner said something, which begins an exchange too, unless the talk after a hand still
    /// goes on. Whoever they speak to comes first, and anyone still waiting to answer keeps
    /// their chance. So does whoever has just sat down.
    pub(crate) fn owner_said(&mut self, line: OwnerLine<'_>) {
        let available = |seat: Seat| line.available.contains(&seat);
        let inferred = || {
            let candidate = if let Some(by) = line.unread_by {
                Some(by)
            } else {
                match line.said.last() {
                    Some(said) if said.by != line.you => {
                        (said.to == To::Table || said.to.includes(line.you)).then_some(said.by)
                    }
                    Some(_) => match &self.after_owner {
                        Some(AfterOwner::Asked(seat)) => Some(*seat),
                        Some(AfterOwner::Pending(seats)) => {
                            seats.iter().copied().find(|seat| available(*seat))
                        }
                        None => None,
                    },
                    None => None,
                }
            };
            candidate.filter(|seat| available(*seat))
        };
        let silent = || {
            line.available
                .iter()
                .copied()
                .min_by_key(|seat| line.said.iter().rposition(|said| said.by == *seat))
        };
        let (answers, why) = if !line.replies.spoken_to.is_empty() {
            (line.replies.spoken_to, Invitation::SpokenTo)
        } else if let Some(seat) = inferred() {
            (vec![seat], Invitation::MayBeFrom(line.you))
        } else {
            (silent().into_iter().collect(), Invitation::SilentLongest)
        };
        self.after_owner = (!answers.is_empty()).then(|| AfterOwner::Pending(answers.clone()));
        if answers.is_empty() {
            return;
        }
        let goes_on = line.coming
            || self.exchange.asking.is_some()
            || !self.exchange.listeners.is_empty()
            || !self.exchange.chances.is_empty();
        match self.exchange.part {
            Part::AfterAHand if goes_on => {}
            Part::Arriving => self.exchange.more = MORE_LINES,
            Part::Hand | Part::AfterAHand => {
                self.exchange.more = MORE_LINES;
                self.exchange.chances.clear();
                self.exchange.part = Part::Hand;
            }
        }
        self.exchange
            .listeners
            .retain(|it| !answers.contains(&it.seat));
        let listeners = answers.iter().copied().map(|seat| Listener {
            seat,
            why,
            asked: false,
        });
        self.exchange.listeners.splice(0..0, listeners);
        self.mentions(line.you, line.replies.mentioned);
    }

    /// Gives this member the open question (`Speak`, `Decide`, or `BuyInOrLeave`), keeping track of
    /// its chance until it finishes or is interrupted. Returns why they may answer a line.
    pub(crate) fn ask(&mut self, seat: Seat) -> Option<Invitation> {
        debug_assert!(self.exchange.asking.is_none());
        let mut why = None;
        if let Some(listener) = self
            .exchange
            .listeners
            .iter_mut()
            .find(|it| it.seat == seat && !it.asked)
        {
            listener.asked = true;
            why = Some(listener.why);
        }
        if let Some(chance) = self
            .exchange
            .chances
            .iter_mut()
            .find(|it| it.seat == seat && !it.asked)
        {
            chance.asked = true;
        }
        self.exchange.asking = Some(Asking { seat, why });
        if why.is_some()
            && matches!(&self.after_owner, Some(AfterOwner::Pending(seats)) if seats.contains(&seat))
        {
            self.after_owner = Some(AfterOwner::Asked(seat));
        }
        why
    }

    /// The open question finished or was withdrawn without keeping its chance. Returns whether it
    /// was a chance to answer a line, including a mention.
    pub(crate) fn finished(&mut self) -> bool {
        let Some(asking) = self.exchange.asking.take() else {
            return false;
        };
        self.exchange
            .listeners
            .retain(|it| !(it.seat == asking.seat && it.asked));
        self.exchange
            .chances
            .retain(|it| !(it.seat == asking.seat && it.asked));
        asking.why.is_some()
    }

    /// The open question was interrupted before its member could answer, so any chance it held
    /// stays at its place with its reason.
    pub(crate) fn interrupted(&mut self) {
        let Some(asking) = self.exchange.asking.take() else {
            return;
        };
        for listener in &mut self.exchange.listeners {
            if listener.seat == asking.seat && listener.asked {
                listener.asked = false;
            }
        }
        for chance in &mut self.exchange.chances {
            if chance.seat == asking.seat && chance.asked {
                chance.asked = false;
            }
        }
    }

    /// This member has left or is going home with no session left, so they hold no chance here.
    pub(crate) fn leaves(&mut self, seat: Seat) {
        self.exchange.listeners.retain(|it| it.seat != seat);
        self.exchange.chances.retain(|it| it.seat != seat);
        if self.exchange.asking.is_some_and(|it| it.seat == seat) {
            self.exchange.asking = None;
        }
    }

    /// Whether this member's open question answers somebody who spoke to them, or—when no open
    /// question is for them—whether they are waiting to answer somebody who spoke to them.
    pub(crate) fn looks_for_an_answer(&self, seat: Seat) -> bool {
        let why = match self.exchange.asking {
            Some(asking) if asking.seat == seat => asking.why,
            _ => self
                .exchange
                .listeners
                .iter()
                .find(|it| it.seat == seat && !it.asked)
                .map(|it| it.why),
        };
        matches!(
            why,
            Some(Invitation::SpokenTo | Invitation::MayBeFrom(_) | Invitation::SilentLongest)
        )
    }

    /// Nobody says any more for now.
    pub(crate) fn closes(&mut self) {
        self.exchange = Exchange::default();
    }

    /// The next member to be asked for something to say, among those who `may`.
    pub(crate) fn next(&self, may: impl Fn(Seat) -> bool) -> Option<Seat> {
        let listeners = self
            .exchange
            .listeners
            .iter()
            .filter(|it| !it.asked)
            .map(|it| it.seat);
        let chances = self
            .exchange
            .chances
            .iter()
            .filter(|it| !it.asked)
            .map(|it| it.seat);
        listeners.chain(chances).find(|seat| may(*seat))
    }

    fn wait(&mut self, by: Seat, replies: Replies) {
        let waiting = &mut self.exchange.listeners;
        for seat in replies.spoken_to {
            if let Some(existing) = waiting.iter_mut().find(|it| it.seat == seat) {
                existing.why = Invitation::SpokenTo;
            } else {
                waiting.push(Listener {
                    seat,
                    why: Invitation::SpokenTo,
                    asked: false,
                });
            }
        }
        // A direct question takes precedence even over a mention still waiting from an
        // earlier line. Keep the order within each group.
        waiting.sort_by_key(|it| matches!(it.why, Invitation::MentionedBy(_)));
        self.mentions(by, replies.mentioned);
    }

    fn mentions(&mut self, by: Seat, mentioned: Vec<Seat>) {
        let waiting = &mut self.exchange.listeners;
        // An open question predates these words. Only a pending invitation can cover them.
        waiting.retain(|it| !it.asked || !mentioned.contains(&it.seat));
        for seat in mentioned {
            if !waiting.iter().any(|it| it.seat == seat) {
                waiting.push(Listener {
                    seat,
                    why: Invitation::MentionedBy(by),
                    asked: false,
                });
            }
        }
    }
}

/// Why a line may not be said.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unsayable {
    /// Nothing in it can be read. Whoever says nothing gives no line.
    NoWords,
    /// It has more characters than [`LONGEST_LINE`].
    TooLong { characters: usize },
    /// The window's typeface has no such letter, or nobody would see it. A line break is one.
    NotInTheTypeface(char),
    /// Something in it reads as an email address.
    EmailAddress,
    /// It is said to somebody who is not at the table, or to the speaker.
    ToNobody,
    /// The speaker has no such face.
    NotTheirFace(Expression),
}

/// Opening marks that may stand right before a name without breaking a boundary.
const OPENS: [char; 9] = [
    '"', '\'', '\u{201c}', '\u{2018}', '\u{201e}', '\u{201a}', '\u{ab}', '(', '[',
];

/// Closing marks that may stand right after a name, or after a sentence-ending mark before it.
const CLOSES: [char; 7] = ['"', '\'', '\u{201d}', '\u{2019}', '\u{bb}', ')', ']'];

/// Members who can answer a line. Only the first group belongs in the address on the line.
pub(crate) struct Replies {
    pub(crate) spoken_to: Vec<Seat>,
    pub(crate) mentioned: Vec<Seat>,
}

/// A member chooses whom to speak to. Their words can give other members a chance too.
pub(crate) fn member_replies<'a>(
    line: &Line,
    you: Seat,
    others: impl Iterator<Item = (Seat, &'a str)>,
) -> Replies {
    let spoken_to = line
        .to
        .seats()
        .iter()
        .copied()
        .filter(|seat| *seat != you)
        .collect();
    let hits = name_hits(&line.words.to_lowercase(), others);
    replies(spoken_to, hits)
}

fn replies(spoken_to: Vec<Seat>, hits: Vec<NameHit>) -> Replies {
    let mut mentioned = Vec::new();
    for NameHit { seat, .. } in hits {
        if !spoken_to.contains(&seat) && !mentioned.contains(&seat) {
            mentioned.push(seat);
        }
    }
    Replies {
        spoken_to,
        mentioned,
    }
}

/// A whole name and its byte positions in the lowercased words.
struct NameHit {
    start: usize,
    end: usize,
    seat: Seat,
}

/// Whole names in the order in which they occur in the lowercased words.
fn name_hits<'a>(words: &str, members: impl Iterator<Item = (Seat, &'a str)>) -> Vec<NameHit> {
    let mut hits = Vec::new();
    for (seat, name) in members {
        let name = name.to_lowercase();
        if name.is_empty() {
            continue;
        }
        for (start, _) in words.match_indices(&name) {
            let end = start + name.len();
            let (before, after) = (&words[..start], &words[end..]);
            let goes_on = |letter: Option<char>| letter.is_some_and(char::is_alphanumeric);
            if goes_on(before.chars().next_back()) || goes_on(after.chars().next()) {
                continue;
            }
            hits.push(NameHit { start, end, seat });
        }
    }
    hits.sort_by_key(|hit| (hit.start, hit.seat));
    hits
}

/// Anyone called out (set apart by a comma or alone at the start or end of a sentence,
/// including names joined by "and" or "&") comes before anyone who is only mentioned.
/// If the owner calls nobody out, they are speaking to everybody they name.
pub(crate) fn owner_replies<'a>(
    words: &str,
    members: impl Iterator<Item = (Seat, &'a str)>,
) -> Replies {
    let words = words.to_lowercase();
    let hits = name_hits(&words, members);
    let mut is_called = vec![false; hits.len()];
    for (index, hit) in hits.iter().enumerate() {
        if sets_apart_before(&words[..hit.start]) && sets_apart_after(&words[hit.end..]) {
            is_called[index] = true;
        }
    }
    // Conjoined vocatives such as "Lucian and Casimir, ..." or "..., Lucian and Casimir."
    let mut start_idx = 0;
    while start_idx < hits.len() {
        let mut end_idx = start_idx;
        while end_idx + 1 < hits.len() {
            let prev_end = hits[end_idx].end;
            let next_start = hits[end_idx + 1].start;
            if prev_end <= next_start && is_conjunction(&words[prev_end..next_start]) {
                end_idx += 1;
            } else {
                break;
            }
        }
        if end_idx > start_idx && sets_apart_before(&words[..hits[start_idx].start]) {
            let last = (start_idx + 1..=end_idx)
                .rfind(|&index| sets_apart_after(&words[hits[index].end..]));
            if let Some(last) = last {
                is_called[start_idx..=last].fill(true);
            }
        }
        start_idx = end_idx + 1;
    }

    let any_called = is_called.iter().any(|&called| called);
    let mut chosen = Vec::new();
    for (hit, &called) in hits.iter().zip(&is_called) {
        if (!any_called || called) && !chosen.contains(&hit.seat) {
            chosen.push(hit.seat);
        }
    }
    replies(chosen, hits)
}

fn is_conjunction(between: &str) -> bool {
    matches!(between.trim(), "and" | "&" | ", and" | ", &")
}

/// Whether what precedes a name ends a sentence or sets the name apart on its left.
fn sets_apart_before(raw_before: &str) -> bool {
    let before = raw_before.trim_end().trim_end_matches(OPENS).trim_end();
    if before.is_empty() {
        return true;
    }
    let without_closes = before.trim_end_matches(CLOSES);
    without_closes.ends_with([
        '.', '!', '?', '\u{2026}', ',', ';', ':', '\u{2014}', '\u{2013}',
    ]) || (raw_before
        .chars()
        .next_back()
        .is_some_and(char::is_whitespace)
        && without_closes.ends_with('-')
        && without_closes[..without_closes.len() - 1]
            .chars()
            .next_back()
            .is_some_and(char::is_whitespace))
}

/// Whether what follows a name ends a sentence or sets the name apart on its right.
fn sets_apart_after(raw_after: &str) -> bool {
    let after = raw_after
        .trim_start()
        .trim_start_matches(CLOSES)
        .trim_start();
    if after.is_empty() {
        return true;
    }
    after.starts_with([
        ',', '.', '!', '?', '\u{2026}', ';', ':', '\u{2014}', '\u{2013}',
    ]) || (raw_after.chars().next().is_some_and(char::is_whitespace)
        && after.starts_with('-')
        && after[1..].chars().next().is_some_and(char::is_whitespace))
}

/// Whether these words may be said, whoever says them. It does not judge what they mean.
pub(crate) fn may_be_said(words: &str) -> Result<(), Unsayable> {
    let characters = words.chars().count();
    if words.trim().is_empty() {
        return Err(Unsayable::NoWords);
    }
    if characters > LONGEST_LINE {
        return Err(Unsayable::TooLong { characters });
    }
    if let Some(letter) = words.chars().find(|letter| !is_drawn(*letter)) {
        return Err(Unsayable::NotInTheTypeface(letter));
    }
    match has_an_address(words) {
        true => Err(Unsayable::EmailAddress),
        false => Ok(()),
    }
}

/// Whether something in these words reads as an email address. An address has something right
/// before its @ and right after it, and everything of that kind counts, so that none gets through
/// by an unusual spelling.
pub(crate) fn has_an_address(words: &str) -> bool {
    let mut signs = words.match_indices('@').map(|(at, _)| at);
    let joins = |at: usize| {
        let (before, after) = (&words[..at], &words[at + 1..]);
        let touches = |letter: Option<char>| letter.is_some_and(|it| !it.is_whitespace());
        touches(before.chars().next_back()) && touches(after.chars().next())
    };
    signs.any(joins)
}

/// Whether the window can draw this letter: see [`LETTERS`].
pub(crate) fn is_drawn(letter: char) -> bool {
    let mut ranges = LETTERS.iter();
    ranges.any(|(first, last)| (first..=last).contains(&&letter))
}

/// The letters that a line or an introduction may hold, as ranges with both ends: everything that
/// the window's typeface can draw, `art/fonts/Nunito-wght.ttf`, but for the soft hyphen, the space
/// without width and the one letter for private use. The window's tests compare it with the
/// typeface.
#[rustfmt::skip]
pub const LETTERS: [(char, char); 121] = [
    ('\u{20}', '\u{7e}'), ('\u{a0}', '\u{ac}'), ('\u{ae}', '\u{132}'), ('\u{134}', '\u{17e}'),
    ('\u{181}', '\u{181}'), ('\u{18a}', '\u{18a}'), ('\u{18f}', '\u{18f}'),
    ('\u{192}', '\u{192}'), ('\u{1a0}', '\u{1a1}'), ('\u{1af}', '\u{1b0}'),
    ('\u{1b3}', '\u{1b4}'), ('\u{1c4}', '\u{1ce}'), ('\u{1d4}', '\u{1d4}'),
    ('\u{1e5}', '\u{1e7}'), ('\u{1e9}', '\u{1eb}'), ('\u{1ef}', '\u{1ef}'),
    ('\u{1fa}', '\u{21b}'), ('\u{21f}', '\u{21f}'), ('\u{226}', '\u{228}'),
    ('\u{22a}', '\u{22d}'), ('\u{230}', '\u{233}'), ('\u{237}', '\u{237}'),
    ('\u{253}', '\u{253}'), ('\u{257}', '\u{257}'), ('\u{259}', '\u{259}'),
    ('\u{292}', '\u{292}'), ('\u{2b9}', '\u{2bc}'), ('\u{2be}', '\u{2bf}'),
    ('\u{2c6}', '\u{2cc}'), ('\u{2d8}', '\u{2dd}'), ('\u{300}', '\u{304}'),
    ('\u{306}', '\u{30c}'), ('\u{30f}', '\u{30f}'), ('\u{311}', '\u{312}'),
    ('\u{31b}', '\u{31b}'), ('\u{323}', '\u{324}'), ('\u{326}', '\u{328}'),
    ('\u{32e}', '\u{32e}'), ('\u{331}', '\u{331}'), ('\u{335}', '\u{335}'),
    ('\u{337}', '\u{338}'), ('\u{394}', '\u{394}'), ('\u{3a3}', '\u{3a3}'),
    ('\u{3a9}', '\u{3a9}'), ('\u{3bc}', '\u{3bc}'), ('\u{3c0}', '\u{3c0}'),
    ('\u{400}', '\u{45f}'), ('\u{462}', '\u{463}'), ('\u{46a}', '\u{46b}'),
    ('\u{472}', '\u{475}'), ('\u{48a}', '\u{4a5}'), ('\u{4a8}', '\u{4ff}'),
    ('\u{510}', '\u{513}'), ('\u{51a}', '\u{51d}'), ('\u{524}', '\u{529}'),
    ('\u{52e}', '\u{52f}'), ('\u{1e08}', '\u{1e09}'), ('\u{1e0c}', '\u{1e0f}'),
    ('\u{1e14}', '\u{1e17}'), ('\u{1e1c}', '\u{1e1d}'), ('\u{1e20}', '\u{1e21}'),
    ('\u{1e24}', '\u{1e25}'), ('\u{1e2a}', '\u{1e2b}'), ('\u{1e2e}', '\u{1e2f}'),
    ('\u{1e36}', '\u{1e37}'), ('\u{1e3a}', '\u{1e3b}'), ('\u{1e42}', '\u{1e49}'),
    ('\u{1e4c}', '\u{1e53}'), ('\u{1e5a}', '\u{1e5b}'), ('\u{1e5e}', '\u{1e69}'),
    ('\u{1e6c}', '\u{1e6f}'), ('\u{1e78}', '\u{1e7b}'), ('\u{1e80}', '\u{1e85}'),
    ('\u{1e8e}', '\u{1e8f}'), ('\u{1e92}', '\u{1e93}'), ('\u{1e97}', '\u{1e97}'),
    ('\u{1e9e}', '\u{1e9e}'), ('\u{1ea0}', '\u{1ef9}'), ('\u{2007}', '\u{200a}'),
    ('\u{2010}', '\u{2010}'), ('\u{2012}', '\u{2015}'), ('\u{2018}', '\u{201a}'),
    ('\u{201c}', '\u{201e}'), ('\u{2020}', '\u{2022}'), ('\u{2026}', '\u{2026}'),
    ('\u{2030}', '\u{2030}'), ('\u{2032}', '\u{2033}'), ('\u{2039}', '\u{203a}'),
    ('\u{2044}', '\u{2044}'), ('\u{2052}', '\u{2052}'), ('\u{2070}', '\u{2070}'),
    ('\u{2074}', '\u{2079}'), ('\u{2080}', '\u{2089}'), ('\u{20a1}', '\u{20a1}'),
    ('\u{20a3}', '\u{20a4}'), ('\u{20a6}', '\u{20a7}'), ('\u{20a9}', '\u{20a9}'),
    ('\u{20ab}', '\u{20ae}'), ('\u{20b1}', '\u{20b2}'), ('\u{20b4}', '\u{20b5}'),
    ('\u{20b8}', '\u{20ba}'), ('\u{20bc}', '\u{20bd}'), ('\u{2113}', '\u{2113}'),
    ('\u{2116}', '\u{2116}'), ('\u{2122}', '\u{2122}'), ('\u{2126}', '\u{2126}'),
    ('\u{212e}', '\u{212e}'), ('\u{2202}', '\u{2202}'), ('\u{2205}', '\u{2206}'),
    ('\u{220f}', '\u{220f}'), ('\u{2211}', '\u{2212}'), ('\u{2215}', '\u{2215}'),
    ('\u{2219}', '\u{221a}'), ('\u{221e}', '\u{221e}'), ('\u{222b}', '\u{222b}'),
    ('\u{2248}', '\u{2248}'), ('\u{2260}', '\u{2260}'), ('\u{2264}', '\u{2265}'),
    ('\u{25ca}', '\u{25ca}'), ('\u{27e8}', '\u{27e9}'), ('\u{fb01}', '\u{fb02}'),
];
