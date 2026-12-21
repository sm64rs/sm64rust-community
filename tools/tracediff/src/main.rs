//! tracediff: compare two traces and report the first difference.
//!
//! A trace is a text file with one line per tick:
//!
//!     <tick> <name>=<value> <name>=<value> ...
//!
//! Ticks start at 0 and rise by one. Lines starting with `#` and empty lines are ignored.
//! Values are compared as text, so `1.0` and `1` differ.
//!
//! Usage: tracediff [--ticks N] REFERENCE CANDIDATE
//! Exit code 0: same. 1: a difference. 2: a trace could not be read or is malformed.

use std::collections::BTreeMap;
use std::fmt;
use std::process::ExitCode;

#[derive(Debug, Clone, PartialEq)]
pub struct Tick {
    pub tick: u64,
    pub fields: BTreeMap<String, String>,
}

#[derive(Debug, PartialEq)]
pub enum ParseError {
    BadTick { line: usize, text: String },
    OutOfOrder { line: usize, expected: u64, found: u64 },
    BadField { line: usize, text: String },
    RepeatedField { line: usize, name: String },
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ParseError::BadTick { line, text } => write!(f, "line {line}: '{text}' is not a tick number"),
            ParseError::OutOfOrder { line, expected, found } => {
                write!(f, "line {line}: expected tick {expected}, found {found}")
            }
            ParseError::BadField { line, text } => write!(f, "line {line}: '{text}' is not name=value"),
            ParseError::RepeatedField { line, name } => write!(f, "line {line}: field '{name}' appears twice"),
        }
    }
}

pub fn parse(text: &str) -> Result<Vec<Tick>, ParseError> {
    let mut out = Vec::new();
    for (i, raw) in text.lines().enumerate() {
        let line = i + 1;
        let raw = raw.trim();
        if raw.is_empty() || raw.starts_with('#') {
            continue;
        }
        let mut words = raw.split_whitespace();
        let first = words.next().unwrap_or("");
        let tick: u64 = first
            .parse()
            .map_err(|_| ParseError::BadTick { line, text: first.to_string() })?;
        let expected = out.len() as u64;
        if tick != expected {
            return Err(ParseError::OutOfOrder { line, expected, found: tick });
        }
        let mut fields = BTreeMap::new();
        for w in words {
            let (name, value) = w
                .split_once('=')
                .filter(|(n, _)| !n.is_empty())
                .ok_or_else(|| ParseError::BadField { line, text: w.to_string() })?;
            if fields.insert(name.to_string(), value.to_string()).is_some() {
                return Err(ParseError::RepeatedField { line, name: name.to_string() });
            }
        }
        out.push(Tick { tick, fields });
    }
    Ok(out)
}

#[derive(Debug, PartialEq)]
pub struct FieldDiff {
    pub name: String,
    pub reference: Option<String>,
    pub candidate: Option<String>,
}

#[derive(Debug, PartialEq)]
pub enum Verdict {
    Same { ticks: usize },
    Empty,
    DurationMismatch { expected: usize, reference: usize, candidate: usize },
    Changed { tick: u64, fields: Vec<FieldDiff> },
    LengthsDiffer { reference: usize, candidate: usize },
}

pub fn compare(reference: &[Tick], candidate: &[Tick]) -> Verdict {
    if reference.is_empty() && candidate.is_empty() {
        return Verdict::Empty;
    }
    for (r, c) in reference.iter().zip(candidate) {
        if r != c {
            let mut names: Vec<&String> = r.fields.keys().chain(c.fields.keys()).collect();
            names.sort();
            names.dedup();
            let fields = names
                .into_iter()
                .filter(|n| r.fields.get(*n) != c.fields.get(*n))
                .map(|n| FieldDiff {
                    name: n.clone(),
                    reference: r.fields.get(n).cloned(),
                    candidate: c.fields.get(n).cloned(),
                })
                .collect();
            return Verdict::Changed { tick: r.tick, fields };
        }
    }
    if reference.len() != candidate.len() {
        return Verdict::LengthsDiffer { reference: reference.len(), candidate: candidate.len() };
    }
    Verdict::Same { ticks: reference.len() }
}

/// Check the independently requested duration before comparing observations.
/// Zero ticks are inconclusive even when both traces are empty.
pub fn compare_requested(reference: &[Tick], candidate: &[Tick], expected: usize) -> Verdict {
    if reference.len() != expected || candidate.len() != expected {
        return Verdict::DurationMismatch {
            expected,
            reference: reference.len(),
            candidate: candidate.len(),
        };
    }
    compare(reference, candidate)
}

fn describe_lengths(reference: usize, candidate: usize) -> String {
    let first = reference.min(candidate);
    let difference = if candidate < reference {
        format!("candidate missing tick {first}")
    } else {
        format!("candidate has extra tick {first}")
    };
    format!("{difference}: reference {reference} ticks, candidate {candidate} ticks (shared ticks match)")
}

fn show(v: &Option<String>) -> &str {
    v.as_deref().unwrap_or("(absent)")
}

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let expected = if args.first().map(String::as_str) == Some("--ticks") {
        if args.len() < 2 {
            eprintln!("--ticks requires a nonnegative integer");
            return ExitCode::from(2);
        }
        let count = match args[1].parse::<usize>() {
            Ok(n) => n,
            Err(_) => {
                eprintln!("--ticks requires a nonnegative integer");
                return ExitCode::from(2);
            }
        };
        args.drain(..2);
        Some(count)
    } else {
        None
    };
    if args.len() != 2 {
        eprintln!("usage: tracediff [--ticks N] REFERENCE CANDIDATE");
        return ExitCode::from(2);
    }
    let mut traces = Vec::new();
    for path in &args {
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("{path}: {e}");
                return ExitCode::from(2);
            }
        };
        match parse(&text) {
            Ok(t) => traces.push(t),
            Err(e) => {
                eprintln!("{path}: {e}");
                return ExitCode::from(2);
            }
        }
    }
    let verdict = match expected {
        Some(n) => compare_requested(&traces[0], &traces[1], n),
        None => compare(&traces[0], &traces[1]),
    };
    match verdict {
        Verdict::Same { ticks } => {
            println!("same: {ticks} ticks");
            ExitCode::SUCCESS
        }
        Verdict::Empty => {
            println!("inconclusive: both traces are empty");
            ExitCode::from(1)
        }
        Verdict::DurationMismatch { expected, reference, candidate } => {
            println!("duration mismatch: expected {expected} ticks, reference {reference}, candidate {candidate}");
            ExitCode::from(1)
        }
        Verdict::Changed { tick, fields } => {
            println!("first difference at tick {tick}");
            for f in fields {
                println!("  {}: reference {}, candidate {}", f.name, show(&f.reference), show(&f.candidate));
            }
            ExitCode::from(1)
        }
        Verdict::LengthsDiffer { reference, candidate } => {
            println!("{}", describe_lengths(reference, candidate));
            ExitCode::from(1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(text: &str) -> Vec<Tick> {
        parse(text).unwrap()
    }

    #[test]
    fn identical_traces_are_same() {
        let a = t("0 x=1 y=2\n1 x=1 y=3\n");
        assert_eq!(compare(&a, &a), Verdict::Same { ticks: 2 });
    }

    #[test]
    fn a_changed_value_names_the_field_and_tick() {
        let a = t("0 x=1 y=2\n1 x=1 y=3\n");
        let b = t("0 x=1 y=2\n1 x=1 y=4\n");
        assert_eq!(
            compare(&a, &b),
            Verdict::Changed {
                tick: 1,
                fields: vec![FieldDiff { name: "y".into(), reference: Some("3".into()), candidate: Some("4".into()) }]
            }
        );
    }

    #[test]
    fn a_field_present_in_only_one_trace_is_a_difference() {
        let a = t("0 x=1\n");
        let b = t("0 x=1 z=0\n");
        assert!(matches!(compare(&a, &b), Verdict::Changed { tick: 0, .. }));
    }

    #[test]
    fn a_lost_tail_is_not_same() {
        let a = t("0 x=1\n1 x=2\n2 x=3\n");
        let b = t("0 x=1\n1 x=2\n");
        assert_eq!(compare(&a, &b), Verdict::LengthsDiffer { reference: 3, candidate: 2 });
    }

    #[test]
    fn empty_traces_are_inconclusive() {
        assert_eq!(compare(&[], &[]), Verdict::Empty);
    }

    #[test]
    fn values_compare_as_text() {
        let a = t("0 x=1\n");
        let b = t("0 x=1.0\n");
        assert!(matches!(compare(&a, &b), Verdict::Changed { .. }));
    }

    #[test]
    fn comments_and_blank_lines_are_ignored() {
        assert_eq!(t("# header\n\n0 x=1\n").len(), 1);
    }

    #[test]
    fn a_repeated_or_skipped_tick_is_refused() {
        assert_eq!(parse("0 x=1\n0 x=1\n"), Err(ParseError::OutOfOrder { line: 2, expected: 1, found: 0 }));
        assert_eq!(parse("0 x=1\n2 x=1\n"), Err(ParseError::OutOfOrder { line: 2, expected: 1, found: 2 }));
    }

    #[test]
    fn malformed_fields_are_refused() {
        assert!(matches!(parse("0 x\n"), Err(ParseError::BadField { .. })));
        assert!(matches!(parse("0 =1\n"), Err(ParseError::BadField { .. })));
        assert!(matches!(parse("0 x=1 x=2\n"), Err(ParseError::RepeatedField { .. })));
        assert!(matches!(parse("a x=1\n"), Err(ParseError::BadTick { .. })));
    }

    #[test]
    fn length_diagnostics_name_the_first_missing_or_extra_tick() {
        assert_eq!(describe_lengths(3, 2), "candidate missing tick 2: reference 3 ticks, candidate 2 ticks (shared ticks match)");
        assert_eq!(describe_lengths(2, 3), "candidate has extra tick 2: reference 2 ticks, candidate 3 ticks (shared ticks match)");
        assert_eq!(compare(&t("0 x=1\n"), &t("0 x=1\n")), Verdict::Same { ticks: 1 });
    }

    #[test]
    fn requested_duration_detects_a_shared_lost_tail() {
        let a = t("0 x=1\n1 x=2\n2 x=3\n");
        assert_eq!(compare_requested(&a, &a, 3), Verdict::Same { ticks: 3 });
        assert_eq!(compare_requested(&a, &a, 4), Verdict::DurationMismatch {
            expected: 4, reference: 3, candidate: 3,
        });
    }

    #[test]
    fn zero_requested_ticks_are_inconclusive() {
        assert_eq!(compare_requested(&[], &[], 0), Verdict::Empty);
        let a = t("0 x=1\n");
        assert_eq!(compare_requested(&a, &a, 0), Verdict::DurationMismatch {
            expected: 0, reference: 1, candidate: 1,
        });
    }
}
