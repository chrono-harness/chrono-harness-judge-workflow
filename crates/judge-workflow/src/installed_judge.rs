#![allow(unexpected_cfgs)]
use vstd::prelude::*;

verus! {
pub fn image_policy(v5: bool, v2: bool, legacy_fields: bool, pinned: bool,
    observed: bool, retained: bool) -> (ok: bool)
    ensures ok == if v5 || v2 { v5 && v2 && !legacy_fields && observed && retained }
        else { pinned },
{
    if v5 || v2 { v5 && v2 && !legacy_fields && observed && retained }
    else { pinned }
}

pub fn executable_entry(regular: bool, access: Option<i32>) -> (ok: bool)
    ensures ok == (regular && access == Some(0i32)),
{
    regular && access == Some(0i32)
}

pub fn resolved_path(matches: Option<bool>) -> (ok: bool)
    ensures ok == (matches == Some(true)),
{
    matches == Some(true)
}

/// Stop at the first entry the operating system reports as executable.
pub fn first_executable<F: Fn(usize) -> bool>(
    count: usize, executable: F,
) -> (first: Option<usize>)
    requires forall|i: usize| i < count ==> executable.requires((i,)),
    ensures match first {
        None => forall|i: usize| i < count ==> executable.ensures((i,), false),
        Some(index) => index < count && executable.ensures((index,), true)
            && forall|i: usize| i < index ==> executable.ensures((i,), false),
    },
{
    let mut i = 0;
    while i < count
        invariant i <= count,
            forall|j: usize| j < count ==> executable.requires((j,)),
            forall|j: usize| j < i ==> executable.ensures((j,), false),
        decreases count - i,
    {
        if executable(i) { return Some(i); }
        i += 1;
    }
    None
}
}

#[cfg(not(verus_keep_ghost))]
use std::path::Path;

#[cfg(not(verus_keep_ghost))]
// verus-boundary ec33ad57ce6cbfe50f38b7a3fe9ac9639ff91de1dd4606d16e8ad64b4837bf27 Stream the resolved file through SHA-256 to compare the current image with its process receipt.
pub(crate) fn image_digest(path: &Path) -> Result<String, String> {
    use sha2::{Digest, Sha256};
    let mut file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut digest = digest_io::IoWrapper(Sha256::new());
    std::io::copy(&mut file, &mut digest).map_err(|e| e.to_string())?;
    Ok(hex::encode(digest.0.finalize()))
}

#[cfg(not(verus_keep_ghost))]
// verus-boundary 996177f8db72ea463bebbac34fcc15d78bd525aa59e123f569d498b28773aa1d Project the registry, actual file and candidate input receipts into image_policy.
pub(crate) fn judge_image(
    config: &serde_json::Value,
    registry: &serde_json::Value,
    definition: &serde_json::Value,
    files: &serde_json::Value,
    actual: &str,
    digest: &str,
) -> bool {
    let v5 = config["schema_version"] == 5;
    let retained = config["environment"]["inputs"]
        .as_array()
        .is_some_and(|inputs| {
            inputs
                .iter()
                .filter(|input| input["location"] == definition["executable"])
                .all(|input| {
                    input["id"]
                        .as_str()
                        .is_some_and(|id| files[id]["sha256"] == digest)
                })
        });
    image_policy(
        v5,
        registry["schema_version"] == 2,
        ["sha256", "version", "binary_id"]
            .iter()
            .any(|key| definition.get(key).is_some()),
        registry["schema_version"] == 1 && definition["sha256"] == digest,
        actual == digest,
        retained,
    )
}

/// The runner records the resolved executable. Re-resolve the registered path
/// when binding the observation so a missing or redirected link fails closed.
#[cfg(not(verus_keep_ghost))]
// verus-boundary d5d13421e24b7d9dd90b612a4064c145b4d034b71c1a42acf6ace9f1800a9d7e Resolve the installed path on the filesystem and pass its equality observation to resolved_path.
pub(crate) fn matches(root: &Path, registered: &str, observed: &Path) -> bool {
    resolved_path(
        root.join(registered)
            .canonicalize()
            .ok()
            .map(|target| target == observed),
    )
}

/// Resolve the delegated runner once in the judge's launch directory. A release
/// may be a separate installation of the same bytes on the current machine.
#[cfg(not(verus_keep_ghost))]
// verus-boundary aadb48684bf5c28d38e3a8c1656264eb662516eb1bd699eff400dd3967810b12 Read PATH and the selected file for first_executable and bind_digest, retaining native I/O errors.
pub(crate) fn bound_runner(
    root: &Path,
    search: &std::ffi::OsStr,
    expected: &str,
) -> Result<std::path::PathBuf, String> {
    use sha2::{Digest, Sha256};
    use std::{env, fs, io};

    let entries: Vec<_> = env::split_paths(search)
        .map(|dir| root.join(dir).join("chrono-harness"))
        .collect();
    let index = first_executable(entries.len(), |i| executable_for_judge(&entries[i]))
        .ok_or("E_EXECUTABLE_BINDING: chrono-harness missing from judge PATH")?;
    let entry = &entries[index];
    let path = entry
        .canonicalize()
        .map_err(|e| format!("E_EXECUTABLE_BINDING: {}: {e}", entry.display()))?;
    let mut file = fs::File::open(&path)
        .map_err(|e| format!("E_EXECUTABLE_BINDING: {}: {e}", path.display()))?;
    let mut digest = digest_io::IoWrapper(Sha256::new());
    io::copy(&mut file, &mut digest)
        .map_err(|e| format!("E_EXECUTABLE_BINDING: {}: {e}", path.display()))?;
    let actual = hex::encode(digest.0.finalize());
    crate::verified_evidence::bind_digest(path, &actual, expected).map_err(|path| {
        format!(
            "E_EXECUTABLE_BINDING: chrono-harness {} has sha256 {actual}, expected {expected}",
            path.display()
        )
    })
}

/// Ask the kernel about execution for this process, including its effective
/// identity and the filesystem's access-control policy.
#[cfg(not(verus_keep_ghost))]
// verus-boundary f8a8129479a0defb60a616ae640f41473091f584e8786e23f2bdf50426cf2c95 Report regular-file metadata and faccessat with effective credentials to executable_entry.
fn executable_for_judge(path: &Path) -> bool {
    use std::{ffi::CString, os::unix::ffi::OsStrExt};
    let regular = path.is_file();
    let access = if regular {
        CString::new(path.as_os_str().as_bytes()).ok().map(|name| {
            // SAFETY: name is NUL-terminated and remains alive for the syscall.
            unsafe { libc::faccessat(libc::AT_FDCWD, name.as_ptr(), libc::X_OK, libc::AT_EACCESS) }
        })
    } else {
        None
    };
    executable_entry(regular, access)
}
