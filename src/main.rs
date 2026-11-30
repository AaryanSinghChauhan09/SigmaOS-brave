#![forbid(unsafe_code)]
//! sigmaos-brave — Brave browser profile & policy manager CLI
//! Backed by `sigmaos_brave::BraveLauncher`. Profiles persist as JSON under
//! `$XDG_CONFIG_HOME/sigmaos/brave-launcher.json` (default `~/.config/sigmaos/`).

use sigmaos_brave::{BraveLauncher, BraveProfile};
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::{exit, Command};

const BINARY_CANDIDATES: &[&str] = &["brave", "brave-browser", "brave-beta"];

fn which(prog: &str) -> Option<PathBuf> {
    for dir in env::split_paths(&env::var_os("PATH")?) {
        let cand = dir.join(prog);
        if cand.is_file() {
            return Some(cand);
        }
    }
    None
}

fn find_binary() -> Option<PathBuf> {
    BINARY_CANDIDATES.iter().find_map(|c| which(c))
}

fn config_path() -> PathBuf {
    let base = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let mut p = env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("/tmp"));
            p.push(".config");
            p
        });
    base.join("sigmaos/brave-launcher.json")
}

fn default_user_data_dir() -> String {
    let home = env::var("HOME").unwrap_or_else(|_| "/tmp".into());
    format!("{home}/.config/BraveSoftware/Brave-Browser")
}

fn load() -> BraveLauncher {
    let binary = find_binary()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "/usr/bin/brave".to_string());
    let mut launcher = BraveLauncher::new(binary, default_user_data_dir());
    if let Ok(text) = fs::read_to_string(config_path()) {
        if let Ok(saved) = serde_json::from_str::<BraveLauncher>(&text) {
            // Rebuild through the validating API.
            let profiles: Vec<BraveProfile> = saved
                .profile_names()
                .iter()
                .filter_map(|n| saved.get_profile(n).ok().cloned())
                .collect();
            let mut rebuilt = BraveLauncher::new(saved.binary_path, saved.user_data_dir);
            for profile in profiles {
                let _ = rebuilt.add_profile(profile);
            }
            return rebuilt;
        }
    }
    let _ = launcher.add_profile(BraveProfile::default_profile());
    launcher
}

fn save(launcher: &BraveLauncher) -> Result<(), String> {
    let path = config_path();
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    }
    let text = serde_json::to_string_pretty(launcher).map_err(|e| e.to_string())?;
    fs::write(&path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-brave <command> [args]");
    eprintln!("commands:");
    eprintln!("  profiles                              list managed profiles");
    eprintln!("  add <name> [--directory D] [--incognito] [--tor] [--flag F]...");
    eprintln!("  args [profile] [url]                  print launch arguments");
    eprintln!("  policy [profile]                      print Chromium policy JSON");
    eprintln!("  launch [profile] [url]                launch Brave");
    eprintln!("  status                                binary + profile summary");
    exit(2);
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let mut launcher = load();
    let result: Result<(), String> = (|| {
        match args[0].as_str() {
            "profiles" => {
                for name in launcher.profile_names() {
                    println!("{name}");
                }
            }
            "add" => {
                if args.len() < 2 {
                    return Err("usage: sigmaos-brave add <name> [--directory D] [--incognito] [--tor] [--flag F]...".into());
                }
                let mut profile = BraveProfile {
                    name: args[1].clone(),
                    ..BraveProfile::default_profile()
                };
                profile.name = args[1].clone();
                let mut i = 2;
                while i < args.len() {
                    match args[i].as_str() {
                        "--directory" => {
                            i += 1;
                            if i >= args.len() {
                                return Err("--directory requires a value".into());
                            }
                            profile.directory = args[i].clone();
                        }
                        "--incognito" => profile.incognito_default = true,
                        "--tor" => profile.tor_enabled = true,
                        "--flag" => {
                            i += 1;
                            if i >= args.len() {
                                return Err("--flag requires a value".into());
                            }
                            profile.extra_flags.push(args[i].clone());
                        }
                        other => return Err(format!("unknown option: {other}")),
                    }
                    i += 1;
                }
                launcher.add_profile(profile).map_err(|e| e.to_string())?;
                save(&launcher)?;
                println!("added profile {}", args[1]);
            }
            "args" => {
                let profile = args.get(1).map(String::as_str).unwrap_or("Default");
                let url = args.get(2).map(String::as_str);
                let launch_args = launcher
                    .build_launch_args(profile, url)
                    .map_err(|e| e.to_string())?;
                println!("{}", launch_args.join(" "));
            }
            "policy" => {
                let profile = args.get(1).map(String::as_str).unwrap_or("Default");
                let json = launcher
                    .render_policy_json(profile)
                    .map_err(|e| e.to_string())?;
                println!("{json}");
            }
            "launch" => {
                let profile = args.get(1).map(String::as_str).unwrap_or("Default");
                let url = args.get(2).map(String::as_str);
                let launch_args = launcher
                    .build_launch_args(profile, url)
                    .map_err(|e| e.to_string())?;
                let binary = find_binary().ok_or_else(|| {
                    format!(
                        "brave binary not found; install one of: {}",
                        BINARY_CANDIDATES.join(", ")
                    )
                })?;
                let status = Command::new(&binary).args(&launch_args).status();
                match status {
                    Ok(s) => exit(s.code().unwrap_or(1)),
                    Err(e) => return Err(format!("failed to launch {}: {e}", binary.display())),
                }
            }
            "status" => {
                match find_binary() {
                    Some(p) => println!("binary: {}", p.display()),
                    None => println!(
                        "binary: not found (install: {})",
                        BINARY_CANDIDATES.join(", ")
                    ),
                }
                println!("profiles: {}", launcher.profile_names().len());
                println!("config: {}", config_path().display());
            }
            other => return Err(format!("unknown command: {other}")),
        }
        Ok(())
    })();
    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("sigmaos-brave: {e}");
            if e.starts_with("unknown command") {
                usage();
            }
            exit(1);
        }
    }
}
