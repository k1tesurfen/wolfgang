//! The dialogue file format (`dialogue/de.yaml`) and its validation.
//!
//! ```yaml
//! start: greet              # entry node
//! after_run: done           # node after a finished run
//! after_cancel: stopped     # node after a cancelled run
//! idle: ["Leg mir was auf den Tisch."]   # lines for an empty desk
//! working: ["Moment …"]                  # lines while converting
//! check:                                  # „Guck mal, die Seite“ (a pasted URL)
//!   looking: ["Moment, ich guck mir {host} an …"]
//!   fine: […]   odd: […]   dns: […]   server: […]   wordpress: […]   # per verdict, with {finding}
//! name:                                   # „Wie darf ich dich nennen?“ on the empty desk
//!   ask_new: […]   ask_known: […]   got: […]   skipped: […]   # one bubble per entry
//! greetings:                              # first greeting of the day in the office
//!   morning: […]   day: […]   evening: […]   night: […]   comeback: […]
//! trophies:                               # the trophy shelf's news
//!   one: […]   several: […]   while_away: […]   pile: […]   level_up: […]   level_up_too: […]
//! nodes:
//!   greet:
//!     mood: happy
//!     say:                                # each entry is one speech bubble
//!       - "Always said"
//!       - ["Variant A", "Variant B"]      # one picked at random
//!       - when: [has_fonts, "!has_images"]
//!         text: "Only if the condition holds, {fonts:eine Schrift:Schriften}"
//!     set: { mode: web }                  # applied when entering
//!     go:                                 # no answers: continue automatically
//!       - { when: [nothing_to_do], to: nothing }
//!       - { to: mode }
//!     answers:
//!       - { label: "Fürs Web", set: { mode: web }, to: web_format }
//!       - { label: "{preset}", each: presets, set: { preset: "{preset}" }, to: confirm }
//!     input: { kind: number, min: 16, max: 16384, unit: px, set: web.max_side, to: next, invalid: ["…"] }
//!     foreach: folders_without_keywords   # node repeats per item ({folder}), then goes to `then`
//!     then: separator
//! ```
//! Targets starting with `@` end the conversation: `@start`, `@cancel`, `@end`.
//!
//! `{user}` is the user's name. Wherever it's used, the same list of variants needs one
//! without it (no name given, or the day's names are used up, see [`crate::named`]).
//! It's allowed in node `say` lines, `greetings`, `trophies` and `name.got`; not in idle,
//! working or check lines, answers or input replies.

use crate::context::{FLAGS, NUMBER_VARS, TEXT_VARS};
use crate::draft::KEYS;
use crate::{named, template};
use serde::Deserialize;
use std::collections::BTreeMap;

pub type Value = serde_norway::Value;

#[derive(Debug, thiserror::Error)]
pub enum ScriptError {
    #[error("YAML: {0}")]
    Yaml(#[from] serde_norway::Error),
    #[error("{0}")]
    Invalid(String),
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Script {
    pub start: String,
    pub after_run: String,
    pub after_cancel: String,
    #[serde(default)]
    pub idle: Vec<String>,
    #[serde(default)]
    pub working: Vec<String>,
    #[serde(default)]
    pub check: CheckLines,
    #[serde(default)]
    pub name: NameLines,
    #[serde(default)]
    pub greetings: Greetings,
    #[serde(default)]
    pub trophies: TrophyLines,
    pub nodes: BTreeMap<String, Node>,
}

/// „Wie darf ich dich nennen?“: asked once on the empty desk. Each entry is one bubble
/// (a line or a list of variants, no conditions). `{name}` everywhere, `{user}` in `got`.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NameLines {
    /// First start ever: Wolfgang introduces himself and asks.
    #[serde(default)]
    pub ask_new: Vec<Line>,
    /// Someone who's used Wolfgang before: asked once after the update.
    #[serde(default)]
    pub ask_known: Vec<Line>,
    /// After a name was given.
    #[serde(default)]
    pub got: Vec<Line>,
    /// After „Sag ich nicht“.
    #[serde(default)]
    pub skipped: Vec<Line>,
}

impl NameLines {
    fn all(&self) -> [(&'static str, &Vec<Line>); 4] {
        [("ask_new", &self.ask_new), ("ask_known", &self.ask_known), ("got", &self.got), ("skipped", &self.skipped)]
    }

    /// The dialogue file has the question (an older custom file may not).
    pub fn present(&self) -> bool {
        self.all().iter().all(|(_, l)| !l.is_empty())
    }

    /// The bubbles for `which` (`ask_new`, `ask_known`, `got`, `skipped`), filled in.
    pub fn say(&self, which: &str, user: Option<&str>, rng: &mut fastrand::Rng) -> Vec<String> {
        let lines = self.all().into_iter().find(|(k, _)| *k == which).map(|(_, l)| l.as_slice()).unwrap_or_default();
        lines
            .iter()
            .filter_map(|l| crate::named::say(&l.variants().into_iter().map(str::to_owned).collect::<Vec<_>>(), user, true, rng, &[]))
            .collect()
    }
}

/// The first time the office goes idle on a day (also when it was left open overnight).
/// Each key is a list of variants for one bubble; an empty list means the usual idle line.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Greetings {
    /// 5–11 o'clock
    #[serde(default)]
    pub morning: Vec<String>,
    /// 11–17 o'clock
    #[serde(default)]
    pub day: Vec<String>,
    /// 17–22 o'clock
    #[serde(default)]
    pub evening: Vec<String>,
    /// 22–5 o'clock
    #[serde(default)]
    pub night: Vec<String>,
    /// After two weeks or more without a greeting (instead of the time of day).
    #[serde(default)]
    pub comeback: Vec<String>,
}

impl Greetings {
    fn all(&self) -> [(&'static str, &Vec<String>); 5] {
        [("morning", &self.morning), ("day", &self.day), ("evening", &self.evening), ("night", &self.night), ("comeback", &self.comeback)]
    }

    pub fn say(&self, g: crate::named::Greeting, user: Option<&str>, rng: &mut fastrand::Rng) -> Option<String> {
        use crate::named::Greeting::*;
        let lines = match g {
            Morning => &self.morning,
            Day => &self.day,
            Evening => &self.evening,
            Night => &self.night,
            Comeback => &self.comeback,
        };
        crate::named::say(lines, user, false, rng, &[])
    }
}

/// What Wolfgang says about new trophies and ranks. `{title}`, `{count}`, `{level}`.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TrophyLines {
    /// One new trophy: `{title}`.
    #[serde(default)]
    pub one: Vec<String>,
    /// A few at once: `{count}`, `{title}` (the last one).
    #[serde(default)]
    pub several: Vec<String>,
    /// The office opens and a pile came in meanwhile (normal mode, command line): `{count}`.
    #[serde(default)]
    pub while_away: Vec<String>,
    /// More than three at once in the office: `{count}`.
    #[serde(default)]
    pub pile: Vec<String>,
    /// A new rank: `{level}`, `{title}`.
    #[serde(default)]
    pub level_up: Vec<String>,
    /// A new rank right after a trophy line: `{level}`, `{title}`.
    #[serde(default)]
    pub level_up_too: Vec<String>,
}

impl TrophyLines {
    const VARS: &[&str] = &["name", "user", "title", "count", "level"];

    fn all(&self) -> [(&'static str, &Vec<String>); 6] {
        [("one", &self.one), ("several", &self.several), ("while_away", &self.while_away), ("pile", &self.pile), ("level_up", &self.level_up), ("level_up_too", &self.level_up_too)]
    }

    /// A line for `key`, filled in; `None` for an unknown key or no lines.
    pub fn say(&self, key: &str, user: Option<&str>, rng: &mut fastrand::Rng, title: &str, count: u64, level: u64) -> Option<String> {
        use crate::template::Var;
        let (_, lines) = self.all().into_iter().find(|(k, _)| *k == key)?;
        crate::named::say(lines, user, false, rng, &[("title", Var::Text(title.to_owned())), ("count", Var::Num(count)), ("level", Var::Num(level))])
    }
}

/// What Wolfgang says about a checked URL. `{host}`, `{finding}` (the most
/// important finding) and `{name}` can be used; one variant is picked at random.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CheckLines {
    pub looking: Vec<String>,
    pub fine: Vec<String>,
    pub odd: Vec<String>,
    pub dns: Vec<String>,
    pub server: Vec<String>,
    pub wordpress: Vec<String>,
}

impl CheckLines {
    const VARS: &[&str] = &["host", "finding", "name"];

    fn all(&self) -> [(&'static str, &Vec<String>); 6] {
        [("looking", &self.looking), ("fine", &self.fine), ("odd", &self.odd), ("dns", &self.dns), ("server", &self.server), ("wordpress", &self.wordpress)]
    }

    /// A line for `key` (`looking` or a verdict), filled in.
    pub fn say(&self, key: &str, host: &str, finding: &str) -> String {
        let lines = self.all().into_iter().find(|(k, _)| *k == key).map(|(_, l)| l.as_slice()).unwrap_or_default();
        let Some(line) = (!lines.is_empty()).then(|| &lines[fastrand::usize(..lines.len())]) else { return String::new() };
        let name = wolfgang_core::character::current().name.clone();
        template::render(line, |v| match v {
            "host" => Some(template::Var::Text(host.to_owned())),
            "finding" => Some(template::Var::Text(finding.to_owned())),
            "name" => Some(template::Var::Text(name.clone())),
            _ => None,
        })
        .trim()
        .to_owned()
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Node {
    #[serde(default)]
    pub mood: Mood,
    #[serde(default)]
    pub say: Vec<Line>,
    #[serde(default)]
    pub set: BTreeMap<String, Value>,
    #[serde(default)]
    pub go: Vec<Go>,
    #[serde(default)]
    pub answers: Vec<Answer>,
    pub input: Option<Input>,
    pub foreach: Option<Foreach>,
    pub then: Option<String>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Mood {
    #[default]
    Neutral,
    Happy,
    Thinking,
    Surprised,
    Proud,
    Sorry,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum Line {
    One(String),
    Variants(Vec<String>),
    When { when: Vec<String>, text: Texts },
}

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum Texts {
    One(String),
    Variants(Vec<String>),
}

impl Line {
    pub fn condition(&self) -> &[String] {
        match self {
            Line::When { when, .. } => when,
            _ => &[],
        }
    }

    pub fn variants(&self) -> Vec<&str> {
        match self {
            Line::One(s) | Line::When { text: Texts::One(s), .. } => vec![s],
            Line::Variants(v) | Line::When { text: Texts::Variants(v), .. } => v.iter().map(String::as_str).collect(),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Go {
    #[serde(default)]
    pub when: Vec<String>,
    pub to: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Answer {
    pub label: String,
    #[serde(default)]
    pub when: Vec<String>,
    #[serde(default)]
    pub set: BTreeMap<String, Value>,
    /// Where to go; may be omitted inside `foreach` nodes (then `then` is used after the last item).
    pub to: Option<String>,
    /// Expand into one answer per item; the item is available as `{preset}`.
    pub each: Option<Each>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Each {
    Presets,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Foreach {
    FoldersWithoutKeywords,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum InputKind {
    Number,
    Text,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub kind: InputKind,
    pub set: String,
    pub to: Option<String>,
    #[serde(default)]
    pub min: Option<u32>,
    #[serde(default)]
    pub max: Option<u32>,
    #[serde(default)]
    pub unit: Option<String>,
    #[serde(default)]
    pub placeholder: Option<String>,
    /// Text inputs: maximum length in characters.
    #[serde(default)]
    pub max_len: Option<usize>,
    /// What Wolfgang says to invalid input. `{input}`, `{min}`, `{max}` are available.
    #[serde(default)]
    pub invalid: Vec<Line>,
}

/// Placeholders only valid in specific spots.
const ITEM_VARS: &[&str] = &["preset", "folder"];
const INPUT_VARS: &[&str] = &["input", "min", "max"];

impl Script {
    pub fn parse(yaml: &str) -> Result<Self, ScriptError> {
        let script: Script = serde_norway::from_str(yaml)?;
        script.validate()?;
        Ok(script)
    }

    /// Catches typos in the dialogue file at load time instead of mid-conversation.
    fn validate(&self) -> Result<(), ScriptError> {
        let mut errors = Vec::new();
        let target_ok = |t: &str| t.starts_with('@') && ["@start", "@cancel", "@end"].contains(&t) || self.nodes.contains_key(t);
        let check_target = |errors: &mut Vec<String>, at: &str, t: &str| {
            if !target_ok(t) {
                errors.push(format!("{at}: Ziel '{t}' gibt es nicht"));
            }
        };
        let check_flags = |errors: &mut Vec<String>, at: &str, when: &[String]| {
            for f in when {
                if !FLAGS.contains(&f.trim_start_matches('!')) {
                    errors.push(format!("{at}: Bedingung '{f}' kenne ich nicht"));
                }
            }
        };
        // Every list with a `{user}` line needs one without (said when there's no name).
        let check_counterpart = |errors: &mut Vec<String>, at: &str, variants: &[&str]| {
            if !variants.is_empty() && variants.iter().all(|v| named::uses_name(v)) {
                errors.push(format!("{at}: zu „{}“ fehlt eine Zeile ohne {{user}}", variants[0]));
            }
        };
        let check_text = |errors: &mut Vec<String>, at: &str, text: &str, extra: &[&str]| {
            if let Err(e) = template::check(text, |name| {
                if NUMBER_VARS.contains(&name) {
                    Some(true)
                } else if TEXT_VARS.contains(&name) || ITEM_VARS.contains(&name) || extra.contains(&name) {
                    Some(false)
                } else {
                    None
                }
            }) {
                errors.push(format!("{at}: {e}"));
            }
        };
        let check_set = |errors: &mut Vec<String>, at: &str, set: &BTreeMap<String, Value>| {
            for k in set.keys() {
                if !KEYS.contains(&k.as_str()) {
                    errors.push(format!("{at}: Einstellung '{k}' kenne ich nicht"));
                }
            }
        };

        for t in [&self.start, &self.after_run, &self.after_cancel] {
            check_target(&mut errors, "Kopf", t);
        }
        for (i, l) in self.idle.iter().chain(&self.working).enumerate() {
            check_text(&mut errors, &format!("idle/working #{i}"), l, &[]);
        }
        // The name question: all four parts or none (then it isn't asked).
        let has_name = self.name.all().iter().any(|(_, l)| !l.is_empty());
        for (key, lines) in self.name.all() {
            if has_name && lines.is_empty() {
                errors.push(format!("name.{key}: keine Zeile"));
            }
            for l in lines {
                if !l.condition().is_empty() {
                    errors.push(format!("name.{key}: hier gibt's keine Bedingungen"));
                }
                for v in l.variants() {
                    let vars: &[&str] = if key == "got" { &["name", "user"] } else { &["name"] };
                    if let Err(e) = template::check(v, |n| vars.contains(&n).then_some(false)) {
                        errors.push(format!("name.{key}: {e}"));
                    }
                }
            }
        }
        for (key, lines) in self.greetings.all() {
            for l in lines {
                if let Err(e) = template::check(l, |n| ["name", "user"].contains(&n).then_some(false)) {
                    errors.push(format!("greetings.{key}: {e}"));
                }
            }
            check_counterpart(&mut errors, &format!("greetings.{key}"), &lines.iter().map(String::as_str).collect::<Vec<_>>());
        }
        let has_trophies = self.trophies.all().iter().any(|(_, l)| !l.is_empty());
        for (key, lines) in self.trophies.all() {
            if has_trophies && lines.is_empty() {
                errors.push(format!("trophies.{key}: keine Zeile"));
            }
            for l in lines {
                if let Err(e) = template::check(l, |n| TrophyLines::VARS.contains(&n).then_some(["count", "level"].contains(&n))) {
                    errors.push(format!("trophies.{key}: {e}"));
                }
            }
            check_counterpart(&mut errors, &format!("trophies.{key}"), &lines.iter().map(String::as_str).collect::<Vec<_>>());
        }
        // Without a `check:` section the URL check has nothing to say; with one, every verdict needs a line.
        let has_check = self.check.all().iter().any(|(_, l)| !l.is_empty());
        for (key, lines) in self.check.all() {
            if has_check && lines.is_empty() {
                errors.push(format!("check.{key}: keine Zeile"));
            }
            for l in lines {
                if let Err(e) = template::check(l, |n| CheckLines::VARS.contains(&n).then_some(false)) {
                    errors.push(format!("check.{key}: {e}"));
                }
            }
        }
        for (id, n) in &self.nodes {
            let at = |what: &str| format!("Knoten '{id}' {what}");
            for l in &n.say {
                check_flags(&mut errors, &at("say"), l.condition());
                for v in l.variants() {
                    check_text(&mut errors, &at("say"), v, &["user"]);
                }
                check_counterpart(&mut errors, &at("say"), &l.variants());
            }
            check_set(&mut errors, &at("set"), &n.set);
            for g in &n.go {
                check_flags(&mut errors, &at("go"), &g.when);
                check_target(&mut errors, &at("go"), &g.to);
            }
            let has_choices = !n.answers.is_empty() || n.input.is_some();
            if has_choices != n.go.is_empty() {
                errors.push(at("braucht entweder 'go' oder Antworten/Eingabe"));
            }
            if n.foreach.is_some() != n.then.is_some() {
                errors.push(at("'foreach' und 'then' gehören zusammen"));
            }
            if let Some(t) = &n.then {
                check_target(&mut errors, &at("then"), t);
            }
            for a in &n.answers {
                check_flags(&mut errors, &at("answer"), &a.when);
                check_text(&mut errors, &at("answer"), &a.label, &[]);
                check_set(&mut errors, &at("answer"), &a.set);
                match &a.to {
                    Some(t) => check_target(&mut errors, &at("answer"), t),
                    None if n.foreach.is_none() => errors.push(at(&format!("Antwort '{}' braucht 'to'", a.label))),
                    None => {}
                }
            }
            if let Some(inp) = &n.input {
                if !KEYS.contains(&inp.set.as_str()) {
                    errors.push(at(&format!("input: Einstellung '{}' kenne ich nicht", inp.set)));
                }
                match &inp.to {
                    Some(t) => check_target(&mut errors, &at("input"), t),
                    None if n.foreach.is_none() => errors.push(at("input braucht 'to'")),
                    None => {}
                }
                if let (Some(lo), Some(hi)) = (inp.min, inp.max) {
                    if lo > hi {
                        errors.push(at("input: min > max"));
                    }
                }
                for l in &inp.invalid {
                    for v in l.variants() {
                        check_text(&mut errors, &at("input.invalid"), v, INPUT_VARS);
                    }
                }
            }
        }
        if errors.is_empty() {
            Ok(())
        } else {
            Err(ScriptError::Invalid(errors.join("\n")))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINI: &str = r#"
start: a
after_run: a
after_cancel: a
nodes:
  a:
    say: ["Hallo {images:ein Foto:Fotos}"]
    answers:
      - { label: Los, set: { mode: web }, to: "@start" }
"#;

    #[test]
    fn parses_a_minimal_script() {
        let s = Script::parse(MINI).unwrap();
        assert_eq!(s.nodes.len(), 1);
    }

    #[test]
    fn reports_all_mistakes_at_once() {
        let bad = MINI
            .replace("to: \"@start\"", "to: nirgendwo")
            .replace("mode: web", "modus: web")
            .replace("{images:", "{bilder:");
        let err = Script::parse(&bad).unwrap_err().to_string();
        assert!(err.contains("'nirgendwo'"), "{err}");
        assert!(err.contains("'modus'"), "{err}");
        assert!(err.contains("bilder"), "{err}");
    }

    #[test]
    fn the_user_needs_a_counterpart_and_stays_out_of_questions() {
        let ok = MINI.replace(r#"say: ["Hallo {images:ein Foto:Fotos}"]"#, r#"say: [["Hallo, {user}!", "Hallo!"]]"#);
        assert!(Script::parse(&ok).is_ok());
        let alone = MINI.replace(r#"say: ["Hallo {images:ein Foto:Fotos}"]"#, r#"say: ["Hallo, {user}!"]"#);
        assert!(Script::parse(&alone).unwrap_err().to_string().contains("ohne {user}"));
        let label = MINI.replace("label: Los", r#"label: "Los, {user}""#);
        assert!(Script::parse(&label).unwrap_err().to_string().contains("user"));
        let idle = format!("idle: [\"Na, {{user}}?\"]\n{MINI}");
        assert!(Script::parse(&idle).is_err(), "not on the empty desk, where it would come up all day");
        let greet = format!("greetings:\n  morning: [\"Moin, {{user}}!\"]\n{MINI}");
        assert!(Script::parse(&greet).unwrap_err().to_string().contains("greetings.morning"));
        let half = format!("name:\n  ask_new: [\"Wie darf ich dich nennen?\"]\n{MINI}");
        assert!(Script::parse(&half).unwrap_err().to_string().contains("name.got"));
    }

    #[test]
    fn rejects_unknown_fields_and_flags() {
        assert!(Script::parse(&MINI.replace("say:", "sag:")).is_err());
        let with_flag = MINI.replace("{ label: Los,", "{ label: Los, when: [hat_bilder],");
        assert!(Script::parse(&with_flag).unwrap_err().to_string().contains("hat_bilder"));
    }
}
