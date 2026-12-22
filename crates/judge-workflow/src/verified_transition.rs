//! Migration admission and rejection reasons consumed by the actual workflow.
#![allow(unexpected_cfgs)]

#[cfg(not(verus_keep_ghost))]
use vstd::prelude::verus;
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg(verus_keep_ghost)]
#[path = "transition.rs"]
pub mod transition;

verus! {

pub fn schema_change(before: u64, after: u64) -> (change: Option<(u64, u64)>)
    ensures change == if before != after { Some((before, after)) } else { None },
{
    if before != after { Some((before, after)) } else { None }
}

#[verifier::prophetic]
pub open spec fn observed_delta<F: Fn(&'static str) -> (u64, u64)>(
    versions: F, key: &'static str, change: Option<(u64, u64)>,
) -> bool {
    exists|pair: (u64, u64)| #[trigger] versions.ensures((key,), pair)
        && change == if pair.0 == pair.1 { None } else { Some(pair) }
}

/// Read a pair for every registry, even when an earlier pair is unchanged.
pub fn schema_changes<F: Fn(&'static str) -> (u64, u64)>(versions: F)
    -> (out: [Option<(u64, u64)>; 5])
    requires forall|key: &'static str| versions.requires((key,)),
    ensures
        observed_delta(versions, "config", out[0]),
        observed_delta(versions, "filemap", out[1]),
        observed_delta(versions, "projects", out[2]),
        observed_delta(versions, "judges", out[3]),
        observed_delta(versions, "workflow", out[4]),
{
    let config = versions("config");
    let filemap = versions("filemap");
    let projects = versions("projects");
    let judges = versions("judges");
    let workflow = versions("workflow");
    [
        schema_change(config.0, config.1),
        schema_change(filemap.0, filemap.1),
        schema_change(projects.0, projects.1),
        schema_change(judges.0, judges.1),
        schema_change(workflow.0, workflow.1),
    ]
}

type Pair = (u64,u64);

pub open spec fn earlier(a: Pair, b: Pair) -> bool {
    a.0 < b.0 || (a.0 == b.0 && a.1 < b.1)
}

pub open spec fn ordered(s: Seq<Pair>) -> bool {
    forall|i:int, j:int| 0 <= i < j < s.len() ==> earlier(s[i],s[j])
}

fn add_pair(pairs: &mut Vec<Pair>, pair: Pair)
    requires ordered(old(pairs)@),
    ensures ordered(final(pairs)@),
        forall|x:Pair| final(pairs)@.contains(x) == (old(pairs)@.contains(x) || x == pair),
{
    let ghost before = pairs@;
    let mut i = 0;
    while i < pairs.len()
        invariant pairs@ == before, ordered(before), i <= before.len(),
            forall|j:int| 0 <= j < i ==> earlier(before[j],pair),
        ensures i == before.len() || earlier(pair,before[i as int]),
        decreases pairs.len() - i,
    {
        let item = pairs[i];
        if item.0 == pair.0 && item.1 == pair.1 {
            assert(before.contains(pair));
            return;
        }
        if item.0 > pair.0 || (item.0 == pair.0 && item.1 > pair.1) { break; }
        i += 1;
    }
    assert(i == before.len() || earlier(pair,before[i as int]));
    assert forall|j:int| i <= j < before.len() implies earlier(pair,before[j]) by {
        if i < j { assert(earlier(before[i as int],before[j])); }
    }
    pairs.insert(i,pair);
    assert forall|a:int,b:int| 0 <= a < b < pairs.len() implies earlier(pairs@[a],pairs@[b]) by {
        if a != i && b != i {
            let p = if a < i { a } else { a-1 };
            let q = if b < i { b } else { b-1 };
            assert(earlier(before[p],before[q]));
        }
    }
    assert(pairs@[i as int] == pair);
    assert(pairs@.contains(pair));
    assert forall|x:Pair| pairs@.contains(x) == (before.contains(x) || x == pair) by {
        if before.contains(x) {
            before.index_of_first_ensures(x);
            let j = before.index_of_first(x).unwrap();
            assert(pairs@[if j < i { j } else { j+1 }] == x);
        }
        if pairs@.contains(x) && x != pair {
            pairs@.index_of_first_ensures(x);
            let j = pairs@.index_of_first(x).unwrap();
            assert(before[if j < i { j } else { j-1 }] == x);
        }
    }
}

/// Keep one row per changed version pair in the original lexicographic order.
pub fn migration_pairs(changes: &[Option<Pair>]) -> (out: Vec<Pair>)
    ensures ordered(out@), forall|x:Pair| out@.contains(x) == changes@.contains(Some(x)),
{
    let mut pairs = Vec::new();
    for i in 0..changes.len()
        invariant ordered(pairs@),
            forall|x:Pair| pairs@.contains(x) == (exists|j:int| 0 <= j < i && changes@[j] == Some(x)),
    {
        if let Some(pair) = changes[i] { add_pair(&mut pairs,pair); }
    }
    pairs
}

/// Emit one admitted row for each distinct pair. Stop at the first
/// failing pair and preserve that diagnostic.
pub fn migration_reports<T, F>(pairs: &[Pair], check: F) -> (out: Result<Vec<T>,(Vec<T>,MigrationError)>)
    where F: Fn(Pair) -> Result<T,MigrationError>,
    requires forall|i:int| 0 <= i < pairs.len() ==> check.requires((pairs@[i],)),
    ensures match out {
        Ok(rows) => rows.len() == pairs.len() &&
            forall|i:int| 0 <= i < rows.len() ==> check.ensures((pairs@[i],),Ok(rows@[i])),
        Err((rows,e)) => rows.len() < pairs.len() && check.ensures((pairs@[rows@.len() as int],),Err(e))
            && forall|j:int| 0 <= j < rows.len() ==> check.ensures((pairs@[j],),Ok(rows@[j])),
    },
{
    let mut rows = Vec::new();
    for i in 0..pairs.len()
        invariant
            rows.len() == i,
            forall|j:int| 0 <= j < pairs.len() ==> check.requires((pairs@[j],)),
            forall|j:int| 0 <= j < i ==> check.ensures((pairs@[j],),Ok(rows@[j])),
    {
        match check(pairs[i]) {
            Ok(row) => rows.push(row),
            Err(e) => return Err((rows,e)),
        }
    }
    Ok(rows)
}

/// Keep the first failure and the exact registered inputs used by the caller.
pub fn transition_inputs<'a, D, Q, O>(
    declaration: Option<(&'a D, Result<&'a Q, &'a str>)>, obligations: Option<&'a O>,
) -> (out: Result<(&'a D, &'a Q, &'a O), &'a str>)
    ensures match declaration {
        None => out == Err::<(&D, &Q, &O), &str>("missing workflow transition declarations"),
        Some((changes, Err(message))) => out == Err::<(&D, &Q, &O), &str>(message),
        Some((changes, Ok(requests))) => match obligations {
            None => out == Err::<(&D, &Q, &O), &str>("E_RETIREMENT: missing obligations"),
            Some(rows) => out == Ok::<(&D, &Q, &O), &str>((changes, requests, rows)),
        },
    },
{
    match declaration {
        None => Err("missing workflow transition declarations"),
        Some((_, Err(message))) => Err(message),
        Some((changes, Ok(requests))) => match obligations {
            None => Err("E_RETIREMENT: missing obligations"),
            Some(rows) => Ok((changes, requests, rows)),
        },
    }
}

/// Complete repairs before test removals, then append owner decisions in declaration order.
pub fn ordered_retirements<T, E, A, D, O>(repairs: A, tests: D, owners: O)
    -> (out: Result<(Vec<T>, Vec<T>), E>)
    where A: FnOnce() -> Result<Vec<T>, E>, D: FnOnce() -> Result<Vec<T>, E>,
          O: FnOnce() -> Result<Vec<T>, E>,
    requires repairs.requires(()), tests.requires(()), owners.requires(()),
    ensures
        match out {
            Ok((decisions, fixes)) => repairs.ensures((), Ok(fixes)) &&
                exists|removed: Vec<T>, retired: Vec<T>|
                    #[trigger] tests.ensures((), Ok(removed))
                    && #[trigger] owners.ensures((), Ok(retired))
                    && decisions@ == removed@ + retired@,
            Err(error) => repairs.ensures((), Err(error)) ||
                ((exists|fixes: Vec<T>| repairs.ensures((), Ok(fixes))) &&
                    (tests.ensures((), Err(error)) ||
                        ((exists|removed: Vec<T>| tests.ensures((), Ok(removed))) &&
                            owners.ensures((), Err(error))))),
        },
{
    let fixes = match repairs() {
        Ok(rows) => rows,
        Err(error) => return Err(error),
    };
    let mut decisions = match tests() {
        Ok(rows) => rows,
        Err(error) => return Err(error),
    };
    let mut retired = match owners() {
        Ok(rows) => rows,
        Err(error) => return Err(error),
    };
    decisions.append(&mut retired);
    Ok((decisions, fixes))
}

pub fn repair_node(node: Option<&str>) -> (out: Result<&str, &str>)
    ensures match node {
        Some(id) => out == Ok::<&str, &str>(id),
        None => out == Err::<&str, &str>("E_RETIREMENT: test node"),
    },
{
    match node { Some(id) => Ok(id), None => Err("E_RETIREMENT: test node") }
}

pub fn repair_target<'a>(node: &'a str, request: Option<Option<&'a str>>) -> (target: &'a str)
    ensures target@ == match request { Some(Some(replacement)) => replacement@, _ => node@ },
{
    match request { Some(Some(replacement)) => replacement, _ => node }
}

pub enum RetirementError {
    ReplacementNotExecuted,
    MissingObligation,
    MissingOldCost,
}

pub open spec fn passed_status(status: Option<&str>) -> bool {
    match status { Some(text) => text@ == "passed"@, None => false }
}

pub open spec fn same_receipt(request: Option<&str>, receipt: Option<Option<&str>>) -> bool {
    match (request, receipt) {
        (None, Some(None)) => true,
        (Some(wanted), Some(Some(actual))) => wanted@ == actual@,
        _ => false,
    }
}

fn test_passed(status: Option<&str>) -> (passed: bool)
    ensures passed == (passed_status(status)),
{
    match status {
        Some(status) => status == "passed",
        None => false,
    }
}

pub fn repair_is_complete(repaired: bool, status: Option<&str>, old_cost: bool) -> (ok: bool)
    ensures ok == (repaired && passed_status(status) && old_cost),
{
    repaired && test_passed(status) && old_cost
}

// A missing receipt differs from a receipt recording retirement without replacement.
fn preserves_obligation(request: Option<&str>, receipt: Option<Option<&str>>) -> (ok: bool)
    ensures ok == (same_receipt(request, receipt)),
{
    match (request, receipt) {
        (None, Some(None)) => true,
        (Some(wanted), Some(Some(actual))) => wanted == actual,
        _ => false,
    }
}

pub fn retirement_status(
    request: Option<&str>, execution: Option<&str>, listed: bool,
    receipt: Option<Option<&str>>, old_cost: bool,
) -> (out: Result<&'static str, RetirementError>)
    ensures
        out == if request.is_some() && !passed_status(execution) {
            Err(RetirementError::ReplacementNotExecuted)
        } else if listed && !same_receipt(request, receipt) {
            Err(RetirementError::MissingObligation)
        } else if !old_cost {
            Err(RetirementError::MissingOldCost)
        } else if request.is_some() {
            Ok("replaced")
        } else {
            Ok("retired")
        },
{
    if request.is_some() && !test_passed(execution) {
        return Err(RetirementError::ReplacementNotExecuted);
    }
    if listed && !preserves_obligation(request, receipt) {
        return Err(RetirementError::MissingObligation);
    }
    if !old_cost {
        return Err(RetirementError::MissingOldCost);
    }
    if request.is_some() { Ok("replaced") } else { Ok("retired") }
}

pub struct ConversionFacts {
    pub process_succeeded: bool,
    pub declared_input_digest_matches: bool,
    pub actual_input_digest_matches: Option<bool>,
    pub output_digest_matches: bool,
    pub decoded_output_matches: Option<bool>,
    pub mappings_match: bool,
}

pub struct MigrationFacts {
    pub declaration_count: usize,
    pub has_script: bool,
    pub conversion_present: bool,
    pub replacement_test_passed: bool,
    pub script_matches: bool,
    pub test_matches: bool,
    pub conversion: Option<ConversionFacts>,
}

pub enum MigrationError {
    DeclarationCount,
    UnexpectedConversion,
    MissingExecution,
    PairMismatch,
    ConversionMismatch,
}

pub open spec fn conversion_admissible(facts: ConversionFacts) -> bool {
    facts.process_succeeded
        && facts.declared_input_digest_matches
        && facts.actual_input_digest_matches == Some(true)
        && facts.output_digest_matches
        && facts.decoded_output_matches == Some(true)
        && facts.mappings_match
}

pub open spec fn migration_admissible(facts: MigrationFacts) -> bool {
    facts.declaration_count == 1
        && if facts.has_script {
            facts.replacement_test_passed
                && facts.conversion_present
                && facts.script_matches
                && facts.test_matches
                && match facts.conversion {
                    Some(conversion) => conversion_admissible(conversion),
                    None => false,
                }
        } else {
            !facts.conversion_present
        }
}

pub open spec fn migration_outcome(facts: MigrationFacts) -> Result<(), MigrationError> {
    if facts.declaration_count != 1 {
        Err(MigrationError::DeclarationCount)
    } else if !facts.has_script {
        if facts.conversion_present { Err(MigrationError::UnexpectedConversion) } else { Ok(()) }
    } else if !facts.replacement_test_passed || !facts.conversion_present {
        Err(MigrationError::MissingExecution)
    } else if !facts.script_matches || !facts.test_matches {
        Err(MigrationError::PairMismatch)
    } else if match facts.conversion {
        Some(conversion) => conversion_admissible(conversion),
        None => false,
    } {
        Ok(())
    } else {
        Err(MigrationError::ConversionMismatch)
    }
}

pub open spec fn migration_error_message(error: MigrationError) -> Seq<char> {
    match error {
        MigrationError::DeclarationCount => "E_MIGRATION_EVIDENCE: missing/ambiguous schema migration"@,
        MigrationError::UnexpectedConversion => "E_MIGRATION_EVIDENCE: actual data conversion requires its declared script/test pair"@,
        MigrationError::MissingExecution => "E_MIGRATION_EVIDENCE: declared data conversion requires its retained execution and passing test"@,
        MigrationError::PairMismatch => "E_MIGRATION_EVIDENCE: declared script/test differs from actual conversion pair"@,
        MigrationError::ConversionMismatch => "E_MIGRATION_EVIDENCE: conversion differs from declaration"@,
    }
}

impl MigrationError {
    pub fn message(self) -> (message: String)
        ensures message@ == migration_error_message(self),
    {
        match self {
            MigrationError::DeclarationCount => "E_MIGRATION_EVIDENCE: missing/ambiguous schema migration".to_string(),
            MigrationError::UnexpectedConversion => "E_MIGRATION_EVIDENCE: actual data conversion requires its declared script/test pair".to_string(),
            MigrationError::MissingExecution => "E_MIGRATION_EVIDENCE: declared data conversion requires its retained execution and passing test".to_string(),
            MigrationError::PairMismatch => "E_MIGRATION_EVIDENCE: declared script/test differs from actual conversion pair".to_string(),
            MigrationError::ConversionMismatch => "E_MIGRATION_EVIDENCE: conversion differs from declaration".to_string(),
        }
    }
}

/// Two distinct matches already establish ambiguity. Retain at most those
/// two rows for migration_row, including identical duplicated declarations.
pub fn declarations<'a,T,F>(rows: &'a [T], accepts: F) -> (out: Vec<&'a T>)
    where F: Fn(&'a T) -> bool,
    requires forall|i:int| 0 <= i < rows.len() ==> accepts.requires((&rows@[i],)),
    ensures
        out.len() == 0 ==> forall|i:int| 0 <= i < rows.len() ==> accepts.ensures((&rows@[i],),false),
        out.len() == 1 ==> exists|i:int| 0 <= i < rows.len() && out@[0] == &rows@[i]
            && accepts.ensures((&rows@[i],),true)
            && forall|j:int| 0 <= j < rows.len() && j != i ==> accepts.ensures((&rows@[j],),false),
        out.len() >= 2 ==> out.len() == 2 && exists|i:int,j:int| 0 <= i < j < rows.len()
            && out@[0] == &rows@[i] && out@[1] == &rows@[j]
            && accepts.ensures((&rows@[i],),true) && accepts.ensures((&rows@[j],),true),
{
    let mut out = Vec::new();
    let ghost mut first:int = -1;
    for i in 0..rows.len()
        invariant
            forall|j:int| 0 <= j < rows.len() ==> accepts.requires((&rows@[j],)),
            (out.len() == 0 && first == -1) || (out.len() == 1 && 0 <= first < i
                && out@[0] == &rows@[first] && accepts.ensures((&rows@[first],),true)),
            forall|j:int| 0 <= j < i && j != first ==> accepts.ensures((&rows@[j],),false),
    {
        if accepts(&rows[i]) {
            out.push(&rows[i]);
            if out.len() == 2 { return out; }
            proof { first = i as int; }
        }
    }
    out
}

/// Check the actual filtered declaration count before the adapter indexes it.
pub fn admit_declaration(count: usize) -> (out: Result<(), MigrationError>)
    ensures out == if count == 1 { Ok(()) } else { Err(MigrationError::DeclarationCount) },
{
    if count == 1 { Ok(()) } else { Err(MigrationError::DeclarationCount) }
}

pub fn migration_row<'a, T>(rows: &[&'a T]) -> (out: Result<&'a T, MigrationError>)
    ensures out == if rows.len() == 1 { Ok(rows[0]) } else { Err(MigrationError::DeclarationCount) },
{
    match admit_declaration(rows.len()) {
        Err(error) => Err(error),
        Ok(()) => Ok(rows[0]),
    }
}

fn conversion_matches(facts: ConversionFacts) -> (admitted: bool)
    ensures admitted == conversion_admissible(facts),
{
    facts.process_succeeded
        && facts.declared_input_digest_matches
        && match facts.actual_input_digest_matches { Some(value) => value, None => false }
        && facts.output_digest_matches
        && match facts.decoded_output_matches { Some(value) => value, None => false }
        && facts.mappings_match
}

/// This function owns both the decision and its rejection classification.
pub fn admit_migration(facts: MigrationFacts) -> (out: Result<(), MigrationError>)
    ensures
        out == migration_outcome(facts),
        out.is_ok() == migration_admissible(facts),
{
    match admit_declaration(facts.declaration_count) {
        Err(error) => return Err(error),
        Ok(()) => {},
    }
    if !facts.has_script {
        return if facts.conversion_present {
            Err(MigrationError::UnexpectedConversion)
        } else {
            Ok(())
        };
    }
    if !facts.replacement_test_passed || !facts.conversion_present {
        return Err(MigrationError::MissingExecution);
    }
    if !facts.script_matches || !facts.test_matches {
        return Err(MigrationError::PairMismatch);
    }
    let matches = match facts.conversion {
        Some(conversion) => conversion_matches(conversion),
        None => false,
    };
    if matches { Ok(()) } else { Err(MigrationError::ConversionMismatch) }
}

}
