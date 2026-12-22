//! Integration certificate binding admission owned by a proved predicate.
#![allow(unexpected_cfgs)]

#[cfg(not(verus_keep_ghost))]
use vstd::prelude::verus;
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg(verus_keep_ghost)]
#[path = "certificate.rs"]
pub mod producer;

verus! {

/// Compare the global plan before replaying the two registration endpoints.
/// Only a confirmed replay permits the retained Projects query.
pub fn replay_collection<T, R, C>(same_plan: bool, replay: R, collect: C)
    -> (out: Result<(), String>)
    where R: FnOnce(bool) -> Result<T, String>, C: FnOnce() -> Result<(), String>,
    requires same_plan ==> replay.requires((true,)), same_plan ==> collect.requires(()),
    ensures if !same_plan {
        out matches Err(e) && e@ == "collected global declaration plan differs"@
    } else {
        exists|reply: Result<T,String>| #[trigger] replay.ensures((true,),reply)
            && match reply {
                Err(e) => out == Err::<(), String>(e),
                Ok(_) => collect.ensures((),out),
            }
    },
{
    if !same_plan { return Err("collected global declaration plan differs".to_string()); }
    replay(true)?;
    collect()
}

/// Return only the bytes passed to a successful write. A preparation
/// failure takes precedence over serialization and filesystem errors.
pub fn publish<E, S, W>(ready: Result<(), E>, encode: S, write: W)
    -> (out: Result<Vec<u8>, E>)
    where S: FnOnce() -> Result<Vec<u8>, E>, W: FnOnce(&Vec<u8>) -> Result<(), E>,
    requires ready.is_ok() ==> encode.requires(()),
        forall|bytes: &Vec<u8>| write.requires((bytes,)),
    ensures match ready {
        Err(e) => out == Err::<Vec<u8>,E>(e),
        Ok(()) => match out {
            Ok(bytes) => encode.ensures((),Ok(bytes)) && write.ensures((&bytes,), Ok(())),
            Err(e) => encode.ensures((),Err(e)) || exists|bytes: Vec<u8>|
                #[trigger] encode.ensures((),Ok(bytes)) && write.ensures((&bytes,),Err(e)),
        },
    },
{
    ready?;
    let bytes = encode()?;
    write(&bytes)?;
    Ok(bytes)
}

pub enum Encoding { Plain, Scoped, Unsupported }

/// Check the complete transport budget before dispatching the retained
/// encoding. An expanded report replaces the original only for validation.
pub fn open_report<T, F>(report: T, transport: Option<(u64,u64)>, encoding: Encoding, expand: F)
    -> (out: Result<T,String>)
    where F: FnOnce(T) -> Result<T,String>,
    requires encoding is Scoped ==> expand.requires((report,)),
    ensures if transport matches Some((bytes,limit)) && bytes > limit {
        out matches Err(e) && e@ == "collected producer metadata and original streams exceed registered bound"@
    } else {
        match encoding {
            Encoding::Plain => out == Ok::<T,String>(report),
            Encoding::Scoped => expand.ensures((report,),out),
            Encoding::Unsupported => out matches Err(e) && e@ == "unsupported producer report encoding"@,
        }
    },
{
    if let Some((bytes,limit)) = transport {
        if !report_fits(bytes,limit) {
            return Err("collected producer metadata and original streams exceed registered bound".to_string());
        }
    }
    match encoding {
        Encoding::Plain => Ok(report),
        Encoding::Scoped => expand(report),
        Encoding::Unsupported => Err("unsupported producer report encoding".to_string()),
    }
}

pub fn report_encoding(present: bool, format: Option<&str>) -> (encoding: Encoding)
    ensures encoding == if !present { Encoding::Plain }
        else if format.is_some() && format.unwrap()@ == "chrono-scoped-report/v1"@ {
            Encoding::Scoped
        } else { Encoding::Unsupported },
{
    if !present { return Encoding::Plain; }
    match format {
        Some(name) if name == "chrono-scoped-report/v1" => Encoding::Scoped,
        _ => Encoding::Unsupported,
    }
}

pub fn integration_branch(kind: Option<&str>) -> (ok: bool)
    ensures ok == (kind.is_some() && kind.unwrap()@ == "integration"@),
{
    match kind { Some(k) => k == "integration", None => false }
}

pub fn producer_tree(actual: &str, expected: &str) -> (ok: bool)
    ensures ok == (actual@ == expected@),
{
    actual == expected
}

/// Wire order for the fields compared before reconstructing the producer's results.
pub fn binding_fields() -> (fields: [&'static str; 8])
    ensures fields[0]@ == "base"@, fields[1]@ == "candidate_tree"@,
        fields[2]@ == "registry_digest"@, fields[3]@ == "executables"@,
        fields[4]@ == "tools"@, fields[5]@ == "environment"@,
        fields[6]@ == "effective_inputs"@, fields[7]@ == "required_tests"@,
{
    ["base", "candidate_tree", "registry_digest", "executables",
     "tools", "environment", "effective_inputs", "required_tests"]
}

pub fn first_mismatch<F: Fn(usize) -> bool>(count: usize, matches: F) -> (first: Option<usize>)
    requires forall|i: usize| i < count ==> matches.requires((i,)),
    ensures match first {
        Some(i) => i < count && matches.ensures((i,), false)
            && forall|j: usize| j < i ==> matches.ensures((j,), true),
        None => forall|i: usize| i < count ==> matches.ensures((i,), true),
    },
{
    let mut i = 0usize;
    while i < count
        invariant i <= count,
            forall|j: usize| j < count ==> matches.requires((j,)),
            forall|j: usize| j < i ==> matches.ensures((j,), true),
        decreases count - i,
    {
        if !matches(i) { return Some(i); }
        i += 1;
    }
    None
}

/// Borrow the first producer's value when every observed output is admissible.
pub fn agreed_output<'a, T, V: Fn(usize) -> bool, E: Fn(usize, usize) -> bool>(
    values: &[&'a T], valid: V, equal: E,
)
    -> (result: Option<&'a T>)
    requires
        forall|i: usize| i < values.len() ==> valid.requires((i,)),
        forall|a: usize, b: usize| a + 1 == b && b < values.len() ==> #[trigger] equal.requires((a, b)),
    ensures match result {
        Some(value) => values.len() > 0 && value == values@[0] &&
            (forall|i: usize| i < values.len() ==> valid.ensures((i,), true)) &&
            (forall|a: usize, b: usize| a + 1 == b && b < values.len() ==> #[trigger] equal.ensures((a, b), true)),
        None => values.len() == 0 ||
            (exists|i: usize| i < values.len() && valid.ensures((i,), false)) ||
            (exists|a: usize, b: usize| a + 1 == b && b < values.len() && #[trigger] equal.ensures((a, b), false)),
    },
{
    if values.len() == 0 { return None; }
    let mut i = 0;
    while i < values.len()
        invariant i <= values.len(),
            forall|k: usize| k < values.len() ==> valid.requires((k,)),
            forall|a: usize, b: usize| a + 1 == b && b < values.len() ==> #[trigger] equal.requires((a, b)),
            forall|k: usize| k < i ==> valid.ensures((k,), true),
            forall|a: usize, b: usize| a + 1 == b && b < i ==> #[trigger] equal.ensures((a, b), true),
        decreases values.len() - i,
    {
        if !valid(i) || (i > 0 && !equal(i - 1, i)) { return None; }
        i += 1;
    }
    Some(values[0])
}

/// Select the exact row observed for one judge. Stop on the second match.
pub fn unique_record<F: Fn(usize) -> bool>(count: usize, matches: F) -> (result: Option<usize>)
    requires forall|i: usize| i < count ==> matches.requires((i,)),
    ensures match result {
        Some(index) => index < count && matches.ensures((index,), true)
            && forall|i: usize| i < count && i != index ==> matches.ensures((i,), false),
        None => (forall|i: usize| i < count ==> matches.ensures((i,), false))
            || exists|a: usize, b: usize| a < b < count && matches.ensures((a,), true)
                && matches.ensures((b,), true),
    },
{
    let mut found: Option<usize> = None;
    let mut i = 0usize;
    while i < count
        invariant i <= count,
            forall|k: usize| k < count ==> matches.requires((k,)),
            match found {
                Some(index) => index < i && matches.ensures((index,), true)
                    && forall|k: usize| k < i && k != index ==> matches.ensures((k,), false),
                None => forall|k: usize| k < i ==> matches.ensures((k,), false),
            },
        decreases count - i,
    {
        if matches(i) {
            if let Some(previous) = found {
                proof { assert(previous < i && matches.ensures((previous,), true)); }
                return None;
            }
            found = Some(i);
        }
        i += 1;
    }
    found
}

#[verifier::prophetic]
pub open spec fn prior_matches<F: Fn(usize) -> Option<usize>, G: Fn(usize, usize) -> bool>(
    find: F, equal: G, i: usize,
) -> bool {
    exists|row: usize| #[trigger] find.ensures((i,), Some(row)) && equal.ensures((i, row), true)
}

#[verifier::prophetic]
pub open spec fn prior_failure<F: Fn(usize) -> Option<usize>, G: Fn(usize, usize) -> bool>(
    find: F, equal: G, count: usize, i: usize, message: &str,
) -> bool {
    &&& i < count
    &&& forall|j: usize| j < i ==> #[trigger] prior_matches(find, equal, j)
    &&& (message == "E_WORKFLOW_EVIDENCE: predecessor not observed" && find.ensures((i,), None))
        || (message == "E_WORKFLOW_EVIDENCE: predecessor differs"
            && exists|row: usize| #[trigger] find.ensures((i,), Some(row))
                && equal.ensures((i, row), false))
}

/// Lookup precedes comparison and the first inconsistent predecessor stops replay.
pub fn check_predecessors<F: Fn(usize) -> Option<usize>, G: Fn(usize, usize) -> bool>(
    count: usize, find: F, equal: G,
) -> (out: Result<(), (usize, &'static str)>)
    requires
        forall|i: usize| i < count ==> find.requires((i,)),
        forall|i: usize, row: usize| i < count && find.ensures((i,), Some(row))
            ==> equal.requires((i, row)),
    ensures match out {
        Ok(()) => forall|i: usize| i < count ==> #[trigger] prior_matches(find, equal, i),
        Err((i, message)) => prior_failure(find, equal, count, i, message),
    },
{
    let mut i = 0usize;
    while i < count
        invariant
            i <= count,
            forall|k: usize| k < count ==> find.requires((k,)),
            forall|k: usize, r: usize| k < count && find.ensures((k,), Some(r))
                ==> equal.requires((k, r)),
            forall|j: usize| j < i ==> #[trigger] prior_matches(find, equal, j),
        decreases count - i,
    {
        let row = match find(i) {
            Some(row) => row,
            None => {
                let message = "E_WORKFLOW_EVIDENCE: predecessor not observed";
                assert(prior_failure(find, equal, count, i, message));
                return Err((i, message));
            },
        };
        if !equal(i, row) {
            let message = "E_WORKFLOW_EVIDENCE: predecessor differs";
            assert(prior_failure(find, equal, count, i, message));
            return Err((i, message));
        }
        assert(prior_matches(find, equal, i));
        i += 1;
    }
    Ok(())
}

/// Bind the fields from the selected row to the retained producer and certificate.
pub fn producer_claim(request_matches: bool, mode: Option<&str>, claim: Option<&str>, digest: &str)
    -> (admitted: bool)
    ensures admitted == (request_matches
        && mode.is_some() && mode.unwrap()@ == "integration_run"@
        && claim.is_some() && claim.unwrap()@ == digest@),
{
    match (mode, claim) {
        (Some(mode), Some(claim)) => request_matches
            && mode == "integration_run" && claim == digest,
        _ => false,
    }
}

/// A retained runner report is consumable only for a successful report status.
pub open spec fn report_status_admissible(status: Seq<char>) -> bool {
    status == "pass"@ || status == "warn"@
}

/// Consume the concrete report status through the proved delivery decision.
pub fn admit_report_status(status: Option<&str>) -> (admitted: bool)
    ensures admitted == match status {
        Some(status) => report_status_admissible(status@),
        None => false,
    },
{
    match status {
        Some(status) => {
            status == "pass" || status == "warn"
        }
        None => false,
    }
}

pub fn admit_certificate_header(schema: Option<u64>, status: Option<&str>) -> (admitted: bool)
    ensures admitted == (schema == Some(1u64) && status.is_some() && status.unwrap()@ == "passed"@),
{
    schema == Some(1u64) && match status {
        Some(status) => status == "passed",
        None => false,
    }
}

pub fn admit_producer_context(schema: Option<u64>, kind: Option<&str>,
    candidate: Option<&str>, producer: &str) -> (admitted: bool)
    ensures admitted == (schema == Some(2u64)
        && kind.is_some() && kind.unwrap()@ == "integration"@
        && candidate.is_some() && candidate.unwrap()@ == producer@),
{
    schema == Some(2u64) && match (kind, candidate) {
        (Some(kind), Some(candidate)) => kind == "integration"
            && candidate == producer,
        _ => false,
    }
}

pub fn report_fits(bytes: u64, limit: u64) -> (admitted: bool)
    ensures admitted == (bytes <= limit),
{
    bytes <= limit
}

pub fn report_outputs() -> (fields: [&'static str; 3])
    ensures fields[0]@ == "execution_plan"@, fields[1]@ == "tests"@,
        fields[2]@ == "effective_inputs"@,
{
    ["execution_plan", "tests", "effective_inputs"]
}

pub fn judge_count_matches(records: usize, observations: usize) -> (admitted: bool)
    ensures admitted == (records as int == observations as int + 1),
{
    records > 0 && records - 1 == observations
}

/// A certificate binding is admissible only when its cardinality and exact
/// field-set checks both hold in the concrete adapter.
pub open spec fn binding_admissible(
    field_count: bool,
    exact_fields: bool,
) -> bool {
    field_count && exact_fields
}

/// Consume the adapted binding facts through the proved certificate rule.
pub fn admit_binding(
    field_count: bool,
    exact_fields: bool,
) -> (admitted: bool)
    ensures admitted == binding_admissible(field_count, exact_fields),
{
    field_count && exact_fields
}

}
