use anyhow::{anyhow, bail, Context, Result};
use clap::{Parser, ValueEnum};
use goblin::pe::PE;
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Parser, Debug)]
#[command(
    name = "discord-phoenix-access-patcher",
    version,
    about = "Automatic patcher for Discord Phoenix access gate"
)]
struct Args {
    #[arg(short, long)]
    input: Option<PathBuf>,
    #[arg(short, long)]
    output: Option<PathBuf>,
    #[arg(short, long)]
    backup: Option<PathBuf>,
    #[arg(long)]
    no_backup: bool,
    #[arg(long)]
    restore: bool,
    #[arg(long)]
    check: bool,
    #[arg(long, default_value = "discord-phoenix-2026-04")]
    profile: Profile,
}

#[derive(Clone, Debug, ValueEnum)]
enum Profile {
    #[value(name = "discord-phoenix-2026-04")]
    DiscordPhoenix202604,
}

#[derive(Clone, Debug)]
struct Patch {
    name: &'static str,
    va: u64,
    original: &'static [u8],
    patched: &'static [u8],
}

fn patches_for(profile: &Profile) -> Vec<Patch> {
    match profile {
        Profile::DiscordPhoenix202604 => vec![
            Patch {
                name: "access_gate_jne_to_jmp",
                va: 0x1457d629d,
                original: &[0x75, 0x74],
                patched: &[0xEB, 0x74],
            },
            Patch {
                name: "can_use_discord_phoenix_default_allow",
                va: 0x14de778be,
                original: &[0xB3, 0x02],
                patched: &[0xB3, 0x01],
            },
            Patch {
                name: "can_use_discord_phoenix_fallback_allow",
                va: 0x14de7794b,
                original: &[0xB3, 0x02],
                patched: &[0xB3, 0x01],
            },
        ],
    }
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex::encode(hasher.finalize())
}

fn default_input() -> Result<PathBuf> {
    let local = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .ok_or_else(|| anyhow!("LOCALAPPDATA not found; pass --input"))?;
    let candidate = local
        .join("DiscordPhoenix")
        .join("app")
        .join("Discord.exe");
    if candidate.exists() {
        return Ok(candidate);
    }
    bail!(
        "DiscordPhoenix.exe not found at {}. Pass --input <path>",
        candidate.display()
    );
}

fn va_to_file_offset(pe: &PE<'_>, va: u64) -> Result<usize> {
    let image_base = pe
        .header
        .optional_header
        .ok_or_else(|| anyhow!("PE missing optional header"))?
        .windows_fields
        .image_base;
    if va < image_base {
        bail!("VA {va:#x} is below image base {image_base:#x}");
    }
    let rva = (va - image_base) as u32;
    for section in &pe.sections {
        let start = section.virtual_address;
        let size = std::cmp::max(section.virtual_size, section.size_of_raw_data);
        let end = start.saturating_add(size);
        if rva >= start && rva < end {
            let delta = rva - start;
            let off = section.pointer_to_raw_data + delta;
            return Ok(off as usize);
        }
    }
    bail!("VA {va:#x} (RVA {rva:#x}) not inside any section");
}

#[derive(Debug)]
enum PatchState {
    Original,
    Patched,
    Unknown,
}

fn inspect_patch(bytes: &[u8], off: usize, patch: &Patch) -> Result<PatchState> {
    let end = off
        .checked_add(patch.original.len())
        .ok_or_else(|| anyhow!("offset overflow"))?;
    let cur = bytes
        .get(off..end)
        .ok_or_else(|| anyhow!("patch offset out of range for {}", patch.name))?;
    if cur == patch.original {
        Ok(PatchState::Original)
    } else if cur == patch.patched {
        Ok(PatchState::Patched)
    } else {
        Ok(PatchState::Unknown)
    }
}

fn main() -> Result<()> {
    let args = Args::parse();
    let input = match args.input {
        Some(p) => p,
        None => default_input()?,
    };
    let input = fs::canonicalize(&input)
        .with_context(|| format!("failed to resolve input path {}", input.display()))?;

    let mut bytes = fs::read(&input).with_context(|| format!("failed to read {}", input.display()))?;
    let pe = PE::parse(&bytes).context("failed to parse PE")?;
    let patches = patches_for(&args.profile);

    println!("[O] target: {}", input.display());
    println!("[O] sha256: {}", sha256_hex(&bytes));
    println!("[O] profile: {:?}", args.profile);

    let mut states = Vec::new();
    for p in &patches {
        let off = va_to_file_offset(&pe, p.va)
            .with_context(|| format!("failed to map VA for {}", p.name))?;
        let state = inspect_patch(&bytes, off, p)?;
        println!(
            "[O] {:<40} va={:#x} off={:#x} state={:?}",
            p.name, p.va, off, state
        );
        states.push((off, state, p.clone()));
    }

    if args.check {
        return Ok(());
    }

    if args.restore {
        let backup = args
            .backup
            .clone()
            .unwrap_or_else(|| default_backup_path(&input));
        if !backup.exists() {
            bail!("backup not found: {}", backup.display());
        }
        let bak = fs::read(&backup).with_context(|| format!("failed to read {}", backup.display()))?;
        fs::write(&input, &bak).with_context(|| format!("failed to restore {}", input.display()))?;
        println!("[O] restored from {}", backup.display());
        return Ok(());
    }

    let any_unknown = states.iter().any(|(_, s, _)| matches!(s, PatchState::Unknown));
    if any_unknown {
        bail!("one or more patch sites do not match expected bytes; refusing to patch");
    }
    let all_patched = states.iter().all(|(_, s, _)| matches!(s, PatchState::Patched));
    if all_patched {
        println!("[O] already patched. nothing to do.");
        return Ok(());
    }

    if !args.no_backup {
        let backup = args
            .backup
            .clone()
            .unwrap_or_else(|| default_backup_path(&input));
        if !backup.exists() {
            fs::write(&backup, &bytes)
                .with_context(|| format!("failed to write backup {}", backup.display()))?;
            println!("[O] backup: {}", backup.display());
        } else {
            println!("[O] backup exists: {}", backup.display());
        }
    }

    for (off, state, patch) in &states {
        if matches!(state, PatchState::Original) {
            let end = off + patch.patched.len();
            bytes[*off..end].copy_from_slice(patch.patched);
            println!("[O] patched: {}", patch.name);
        }
    }

    let out = args.output.unwrap_or_else(|| input.clone());
    if let Some(parent) = out.parent() {
        fs::create_dir_all(parent).ok();
    }
    fs::write(&out, &bytes).with_context(|| format!("failed to write {}", out.display()))?;
    println!("[O] wrote: {}", out.display());
    println!("[O] sha256(after): {}", sha256_hex(&bytes));
    println!("[O] done.");
    Ok(())
}

fn default_backup_path(input: &Path) -> PathBuf {
    let mut os = input.as_os_str().to_os_string();
    os.push(".bak_access");
    PathBuf::from(os)
}


