use sigmaos_brave::{BraveLauncher, BraveProfile};
use std::env;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();
    let cmd = args.get(1).map(String::as_str).unwrap_or("help");

    let mut launcher = BraveLauncher::new("/usr/bin/brave", "~/.config/BraveSoftware/Brave-Browser");
    let _ = launcher.add_profile(BraveProfile::default_profile());

    match cmd {
        "args" => {
            let profile = args.get(2).map(String::as_str).unwrap_or("Default");
            match launcher.build_launch_args(profile, args.get(3).map(String::as_str)) {
                Ok(launch_args) => println!("{}", launch_args.join(" ")),
                Err(e) => {
                    eprintln!("Error: {}", e);
                    process::exit(1);
                }
            }
        }
        "policy" => {
            let profile = args.get(2).map(String::as_str).unwrap_or("Default");
            match launcher.render_policy_json(profile) {
                Ok(json) => println!("{}", json),
                Err(e) => {
                    eprintln!("Error: {}", e);
                    process::exit(1);
                }
            }
        }
        _ => {
            println!("sigmaos-brave - Brave Browser Profile & Policy Manager");
            println!("Usage:");
            println!("  sigmaos-brave args [profile] [url]");
            println!("  sigmaos-brave policy [profile]");
        }
    }
}
