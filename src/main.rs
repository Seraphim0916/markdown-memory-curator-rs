#![forbid(unsafe_code)]

mod markdown;

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const USAGE: &str =
    "Usage: markdown-memory-curator-rs [--vault DIR] propose|nightly|status|approve ID...";

struct Proposal {
    path: PathBuf,
    lines: Vec<usize>,
}

type Queue = BTreeMap<String, Proposal>;

fn directory(path: &Path) -> Result<()> {
    match fs::create_dir(path) {
        Err(e) if e.kind() != std::io::ErrorKind::AlreadyExists => return Err(e.into()),
        _ => (),
    }
    if !path.symlink_metadata()?.is_dir() {
        return Err(format!("expected real directory: {}", path.display()).into());
    }
    Ok(())
}

fn scan(root: &Path, dir: &Path, queue: &mut Queue) -> Result<()> {
    for item in fs::read_dir(dir)? {
        let item = item?;
        let path = item.path();
        let ty = item.file_type()?;
        if item.file_name().to_string_lossy().starts_with('.') || ty.is_symlink() {
            continue;
        }
        if ty.is_dir() {
            scan(root, &path, queue)?;
        } else if ty.is_file()
            && path
                .extension()
                .is_some_and(|s| s.eq_ignore_ascii_case("md"))
        {
            let text = fs::read_to_string(&path)?;
            let (_, lines) = markdown::curate(&text);
            if !lines.is_empty() {
                let path = path.strip_prefix(root)?.to_owned();
                let id = fingerprint(&path, &text)?;
                queue.insert(id, Proposal { path, lines });
            }
        }
    }
    Ok(())
}

fn fingerprint(path: &Path, text: &str) -> Result<String> {
    let name = path.to_str().ok_or("non-UTF-8 file name")?;
    if name.chars().any(char::is_control) {
        return Err("control character in file name".into());
    }
    let mut hash = DefaultHasher::new();
    (name, text).hash(&mut hash);
    Ok(format!("{:016x}", hash.finish()))
}

fn replace(path: &Path, data: &[u8], permissions: Option<fs::Permissions>) -> Result<()> {
    let dir = path.parent().ok_or("missing parent")?;
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let tmp = dir.join(format!(".staged-{}-{stamp}", std::process::id()));
    let mut staged = File::options()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&tmp)?;
    staged.write_all(data)?;
    if let Some(mode) = permissions {
        staged.set_permissions(mode)?;
    }
    staged.sync_all()?;
    fs::rename(tmp, path)?;
    File::open(dir)?.sync_all()?;
    Ok(())
}

fn apply(root: &Path, backups: &Path, id: &str, proposal: &Proposal) -> Result<()> {
    let path = root.join(&proposal.path);
    let metadata = path.symlink_metadata()?;
    if !metadata.is_file() || path.canonicalize()? != path {
        return Err("source is no longer a regular file".into());
    }
    let original = fs::read_to_string(&path)?;
    let (new, lines) = markdown::curate(&original);
    if fingerprint(&proposal.path, &original)? != id || lines != proposal.lines {
        return Err(format!("stale proposal {id}").into());
    }

    let backup = backups.join(format!("{id}.md"));
    if backup.try_exists()? {
        if !backup.symlink_metadata()?.is_file() || fs::read(&backup)? != original.as_bytes() {
            return Err("conflicting backup".into());
        }
    } else {
        replace(&backup, original.as_bytes(), None)?;
    }
    if fs::read(&path)? != original.as_bytes() {
        return Err("source changed during approval".into());
    }
    replace(&path, new.as_bytes(), Some(metadata.permissions()))?;
    println!("approved {id} backup={}", backup.display());
    Ok(())
}

fn describe(id: &str, proposal: &Proposal) -> String {
    format!(
        "{id}\t{}\tremove lines {:?}\n",
        proposal.path.display(),
        proposal.lines
    )
}

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1).peekable();
    let vault = if args.peek().is_some_and(|a| a == "--vault") {
        args.next();
        PathBuf::from(args.next().ok_or(USAGE)?)
    } else {
        PathBuf::from(".")
    };
    let action = args.next().ok_or(USAGE)?;
    if matches!(action.as_str(), "-h" | "--help") {
        println!("{USAGE}");
        return Ok(());
    }
    let ids: BTreeSet<_> = args.collect();
    if !matches!(
        action.as_str(),
        "propose" | "nightly" | "status" | "approve"
    ) || (action == "approve") == ids.is_empty()
    {
        return Err(USAGE.into());
    }
    let root = vault.canonicalize()?;
    let state = root.join(".curator");
    directory(&state)?;
    let lock = File::open(&state)?;
    lock.try_lock().map_err(|_| "vault is busy")?;
    let path = state.join("pending.tsv");
    if path.try_exists()? && !path.symlink_metadata()?.is_file() {
        return Err("invalid queue file".into());
    }
    let mut pending = if path.try_exists()? {
        fs::read_to_string(&path)?
    } else {
        String::new()
    };
    if action != "status" {
        let mut current = Queue::new();
        scan(&root, &root, &mut current)?;
        if action == "approve" {
            // Paths are always taken from the fresh scan, never from queue data.
            for id in &ids {
                let proposal = current.get(id).ok_or("unknown or stale proposal")?;
                if !pending
                    .split_inclusive('\n')
                    .any(|line| line == describe(id, proposal))
                {
                    return Err(format!("not pending: {id}").into());
                }
            }
            let backups = state.join("backups");
            directory(&backups)?;
            for id in ids {
                apply(&root, &backups, &id, &current[&id])?;
                pending = pending.replace(&describe(&id, &current[&id]), "");
                replace(&path, pending.as_bytes(), None)?;
            }
        } else {
            pending = current.iter().map(|(id, p)| describe(id, p)).collect();
            replace(&path, pending.as_bytes(), None)?;
        }
    }
    println!("{pending}pending={}", pending.lines().count());
    Ok(())
}
