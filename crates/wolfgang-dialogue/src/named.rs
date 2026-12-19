//! The user's name in Wolfgang's lines (`{user}`).
//!
//! Lines with `{user}` sit among the other variants and are drawn like any of them, but
//! only if the user gave a name, and at most [`PER_DAY`] times a day: plenty of people
//! leave the office open for weeks, so „once per start“ would mean „never“ for some and
//! a count that never resets for others. The count is per process (app or command line)
//! and starts over when the date changes.

use crate::template::{self, Var};
use chrono::{Local, NaiveDate, Timelike};
use std::sync::Mutex;

/// The placeholder.
pub const USER: &str = "{user}";
/// Most lines with the user's name per day.
pub const PER_DAY: u32 = 3;
/// After this many days without a greeting, Wolfgang greets with a comeback line.
pub const COMEBACK_DAYS: i64 = 14;

pub fn uses_name(text: &str) -> bool {
    text.contains(USER)
}

/// How many named lines are left today.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Budget {
    day: Option<NaiveDate>,
    used: u32,
}

impl Budget {
    pub const fn new() -> Self {
        Self { day: None, used: 0 }
    }

    pub fn left(&self, today: NaiveDate) -> bool {
        self.day != Some(today) || self.used < PER_DAY
    }

    pub fn spend(&mut self, today: NaiveDate) {
        if self.day != Some(today) {
            *self = Self { day: Some(today), used: 0 };
        }
        self.used += 1;
    }
}

static BUDGET: Mutex<Budget> = Mutex::new(Budget::new());

fn today() -> NaiveDate {
    Local::now().date_naive()
}

/// A line with the name may be said now.
pub fn available() -> bool {
    BUDGET.lock().unwrap_or_else(|e| e.into_inner()).left(today())
}

/// A line with the name was said.
pub fn spend() {
    BUDGET.lock().unwrap_or_else(|e| e.into_inner()).spend(today());
}

/// The variants that may be said: with `named`, all of them; otherwise only those without
/// `{user}` (the dialogue file guarantees there is one wherever `{user}` is used).
pub fn pool(variants: &[String], named: bool) -> Vec<String> {
    variants.iter().filter(|v| named || !uses_name(v)).cloned().collect()
}

/// One variant, filled in (`{name}` = the character, `{user}` = the user, plus `vars`).
/// `always_named`: the line is about the name itself (no budget, none spent).
pub fn say(variants: &[String], user: Option<&str>, always_named: bool, rng: &mut fastrand::Rng, vars: &[(&str, Var)]) -> Option<String> {
    let named = user.is_some() && (always_named || available());
    let pool = pool(variants, named);
    let line = pool.get(rng.usize(..pool.len().max(1)))?;
    if uses_name(line) && !always_named {
        spend();
    }
    let character = wolfgang_core::character::current().name.clone();
    let text = template::render(line, |n| match n {
        "name" => Some(Var::Text(character.clone())),
        "user" => user.map(|u| Var::Text(u.to_owned())),
        _ => vars.iter().find(|(k, _)| *k == n).map(|(_, v)| v.clone()),
    });
    Some(text.trim().to_owned())
}

/// Which greeting fits: after [`COMEBACK_DAYS`] away a comeback, otherwise by the hour.
/// `None` if Wolfgang already greeted today.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Greeting {
    Morning,
    Day,
    Evening,
    Night,
    Comeback,
}

pub fn greeting(last: Option<NaiveDate>, now: chrono::DateTime<Local>) -> Option<Greeting> {
    let today = now.date_naive();
    if last == Some(today) {
        return None;
    }
    if last.is_some_and(|d| (today - d).num_days() >= COMEBACK_DAYS) {
        return Some(Greeting::Comeback);
    }
    Some(match now.hour() {
        5..=10 => Greeting::Morning,
        11..=16 => Greeting::Day,
        17..=21 => Greeting::Evening,
        _ => Greeting::Night,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn budget_runs_out_and_comes_back_the_next_day() {
        let d1 = NaiveDate::from_ymd_opt(2026, 12, 20).unwrap();
        let mut b = Budget::new();
        for _ in 0..PER_DAY {
            assert!(b.left(d1));
            b.spend(d1);
        }
        assert!(!b.left(d1));
        assert!(b.left(d1.succ_opt().unwrap()), "a new day, without a restart");
    }

    #[test]
    fn lines_with_the_name_only_with_a_name() {
        let v = vec!["Moin, {user}!".to_string(), "Moin!".to_string()];
        assert_eq!(pool(&v, false), ["Moin!"]);
        assert_eq!(pool(&v, true).len(), 2);
        let mut rng = fastrand::Rng::with_seed(1);
        for _ in 0..20 {
            assert_eq!(say(&v, None, false, &mut rng, &[]).as_deref(), Some("Moin!"));
        }
        let got = say(&["{user}, schöner Name.".into()], Some("Sanne"), true, &mut rng, &[]);
        assert_eq!(got.as_deref(), Some("Sanne, schöner Name."));
        let trophy = say(&["„{title}“ steht im Regal.".into()], None, false, &mut rng, &[("title", Var::Text("Formatgenie".into()))]);
        assert_eq!(trophy.as_deref(), Some("„Formatgenie“ steht im Regal."));
        assert_eq!(say(&[], Some("Sanne"), false, &mut rng, &[]), None);
    }

    #[test]
    fn greetings_once_a_day_by_the_hour() {
        let at = |d: u32, h: u32| Local.with_ymd_and_hms(2026, 12, d, h, 0, 0).unwrap();
        let day = |d: u32| NaiveDate::from_ymd_opt(2026, 12, d).unwrap();
        assert_eq!(greeting(Some(day(20)), at(20, 9)), None, "already greeted today");
        assert_eq!(greeting(Some(day(19)), at(20, 8)), Some(Greeting::Morning));
        assert_eq!(greeting(None, at(20, 13)), Some(Greeting::Day));
        assert_eq!(greeting(Some(day(19)), at(20, 19)), Some(Greeting::Evening));
        assert_eq!(greeting(Some(day(19)), at(20, 23)), Some(Greeting::Night));
        assert_eq!(greeting(Some(day(19)), at(20, 3)), Some(Greeting::Night));
        assert_eq!(greeting(Some(day(1)), at(20, 9)), Some(Greeting::Comeback));
        assert_eq!(greeting(Some(day(7)), at(20, 9)), Some(Greeting::Morning), "13 days isn't long yet");
    }
}
