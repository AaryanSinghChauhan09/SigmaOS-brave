#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use thiserror::Error;

/// Errors returned by the Brave launcher and profile manager.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum BraveError {
    #[error("profile name cannot be empty")]
    EmptyProfileName,

    #[error("profile '{0}' already exists")]
    DuplicateProfile(String),

    #[error("profile '{0}' not found")]
    ProfileNotFound(String),

    #[error("invalid flag '{0}': must start with '--'")]
    InvalidFlag(String),

    #[error("JSON serialization error: {0}")]
    JsonError(String),
}

/// Shields level for Brave privacy controls.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ShieldsLevel {
    Standard,
    Aggressive,
}

/// Enterprise/user privacy policy for Brave.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BravePolicy {
    pub shields_level: ShieldsLevel,
    pub dns_over_https_mode: String,
    pub block_fingerprinting: bool,
    pub https_only: bool,
    pub disable_telemetry: bool,
    pub disable_rewards: bool,
}

impl Default for BravePolicy {
    fn default() -> Self {
        Self {
            shields_level: ShieldsLevel::Aggressive,
            dns_over_https_mode: "automatic".to_string(),
            block_fingerprinting: true,
            https_only: true,
            disable_telemetry: true,
            disable_rewards: true,
        }
    }
}

/// A managed Brave browser profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BraveProfile {
    pub name: String,
    pub directory: String,
    pub incognito_default: bool,
    pub tor_enabled: bool,
    pub extra_flags: Vec<String>,
    pub policy: BravePolicy,
}

impl BraveProfile {
    pub fn default_profile() -> Self {
        Self {
            name: "Default".to_string(),
            directory: "Default".to_string(),
            incognito_default: false,
            tor_enabled: false,
            extra_flags: vec!["--no-first-run".to_string()],
            policy: BravePolicy::default(),
        }
    }
}

/// Profile manager and launch-argument builder for Brave.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BraveLauncher {
    pub binary_path: String,
    pub user_data_dir: String,
    profiles: BTreeMap<String, BraveProfile>,
}

impl BraveLauncher {
    pub fn new(binary_path: impl Into<String>, user_data_dir: impl Into<String>) -> Self {
        Self {
            binary_path: binary_path.into(),
            user_data_dir: user_data_dir.into(),
            profiles: BTreeMap::new(),
        }
    }

    /// Adds a validated profile to the launcher.
    pub fn add_profile(&mut self, profile: BraveProfile) -> Result<(), BraveError> {
        if profile.name.trim().is_empty() || profile.directory.trim().is_empty() {
            return Err(BraveError::EmptyProfileName);
        }
        if self.profiles.contains_key(&profile.name) {
            return Err(BraveError::DuplicateProfile(profile.name));
        }
        for flag in &profile.extra_flags {
            if !flag.starts_with("--") {
                return Err(BraveError::InvalidFlag(flag.clone()));
            }
        }
        self.profiles.insert(profile.name.clone(), profile);
        Ok(())
    }

    pub fn get_profile(&self, name: &str) -> Result<&BraveProfile, BraveError> {
        self.profiles
            .get(name)
            .ok_or_else(|| BraveError::ProfileNotFound(name.to_string()))
    }

    /// Names of all managed profiles, in sorted order.
    pub fn profile_names(&self) -> Vec<String> {
        self.profiles.keys().cloned().collect()
    }

    /// Builds CLI arguments for launching Brave with the specified profile.
    pub fn build_launch_args(
        &self,
        profile_name: &str,
        url: Option<&str>,
    ) -> Result<Vec<String>, BraveError> {
        let profile = self.get_profile(profile_name)?;
        let mut args = vec![
            format!("--user-data-dir={}", self.user_data_dir),
            format!("--profile-directory={}", profile.directory),
        ];

        if profile.incognito_default {
            args.push("--incognito".to_string());
        }
        if profile.tor_enabled {
            args.push("--tor".to_string());
        }
        for flag in &profile.extra_flags {
            args.push(flag.clone());
        }
        if let Some(target) = url {
            if !target.trim().is_empty() {
                args.push(target.to_string());
            }
        }
        Ok(args)
    }

    /// Renders Chromium/Brave policy JSON for a profile.
    pub fn render_policy_json(&self, profile_name: &str) -> Result<String, BraveError> {
        let profile = self.get_profile(profile_name)?;
        let policy_map = serde_json::json!({
            "BraveRewardsDisabled": profile.policy.disable_rewards,
            "MetricsReportingEnabled": !profile.policy.disable_telemetry,
            "DnsOverHttpsMode": profile.policy.dns_over_https_mode,
            "HttpsOnlyMode": if profile.policy.https_only { "force_enabled" } else { "allowed" },
            "BraveShieldsDisabledForUrls": [],
        });
        serde_json::to_string_pretty(&policy_map).map_err(|e| BraveError::JsonError(e.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_launch_args_aaa() {
        // Arrange
        let mut launcher = BraveLauncher::new("/usr/bin/brave", "/home/user/.config/BraveSoftware");
        let mut work = BraveProfile::default_profile();
        work.name = "Work".to_string();
        work.directory = "Profile 1".to_string();
        work.incognito_default = true;
        launcher.add_profile(work).expect("add profile");

        // Act
        let args = launcher
            .build_launch_args("Work", Some("https://sigmaos.org"))
            .expect("build args");

        // Assert
        assert!(args.contains(&"--user-data-dir=/home/user/.config/BraveSoftware".to_string()));
        assert!(args.contains(&"--profile-directory=Profile 1".to_string()));
        assert!(args.contains(&"--incognito".to_string()));
        assert_eq!(args.last().map(String::as_str), Some("https://sigmaos.org"));
    }

    #[test]
    fn test_duplicate_profile_rejected_aaa() {
        // Arrange
        let mut launcher = BraveLauncher::new("/usr/bin/brave", "/tmp/brave");
        launcher
            .add_profile(BraveProfile::default_profile())
            .expect("first add");

        // Act
        let result = launcher.add_profile(BraveProfile::default_profile());

        // Assert
        assert_eq!(
            result,
            Err(BraveError::DuplicateProfile("Default".to_string()))
        );
    }

    #[test]
    fn test_render_policy_json_aaa() {
        // Arrange
        let mut launcher = BraveLauncher::new("/usr/bin/brave", "/tmp/brave");
        launcher
            .add_profile(BraveProfile::default_profile())
            .expect("add default");

        // Act
        let json = launcher
            .render_policy_json("Default")
            .expect("render policy");

        // Assert
        assert!(json.contains("\"BraveRewardsDisabled\": true"));
        assert!(json.contains("\"MetricsReportingEnabled\": false"));
        assert!(json.contains("\"HttpsOnlyMode\": \"force_enabled\""));
    }

    #[test]
    fn test_empty_profile_name_rejected() {
        // Arrange
        let mut launcher = BraveLauncher::new("/usr/bin/brave", "/tmp/brave");
        let mut profile = BraveProfile::default_profile();
        profile.name = "  ".to_string();

        // Act
        let result = launcher.add_profile(profile);

        // Assert
        assert_eq!(result, Err(BraveError::EmptyProfileName));
    }

    #[test]
    fn test_invalid_flag_rejected() {
        // Arrange
        let mut launcher = BraveLauncher::new("/usr/bin/brave", "/tmp/brave");
        let mut profile = BraveProfile::default_profile();
        profile.extra_flags = vec!["-not-a-double-dash".to_string()];

        // Act
        let result = launcher.add_profile(profile);

        // Assert
        assert_eq!(
            result,
            Err(BraveError::InvalidFlag("-not-a-double-dash".to_string()))
        );
    }

    #[test]
    fn test_profile_not_found() {
        // Arrange
        let launcher = BraveLauncher::new("/usr/bin/brave", "/tmp/brave");

        // Act
        let result = launcher.get_profile("nonexistent");

        // Assert
        assert_eq!(
            result,
            Err(BraveError::ProfileNotFound("nonexistent".to_string()))
        );
    }

    #[test]
    fn test_profile_names() {
        // Arrange
        let mut launcher = BraveLauncher::new("/usr/bin/brave", "/tmp/brave");
        let mut profile1 = BraveProfile::default_profile();
        profile1.name = "Personal".to_string();
        let mut profile2 = BraveProfile::default_profile();
        profile2.name = "Work".to_string();
        launcher.add_profile(profile1).unwrap();
        launcher.add_profile(profile2).unwrap();

        // Act
        let names = launcher.profile_names();

        // Assert
        assert_eq!(names.len(), 2);
        assert!(names.contains(&"Personal".to_string()));
        assert!(names.contains(&"Work".to_string()));
    }

    #[test]
    fn test_tor_profile_launch_args() {
        // Arrange
        let mut launcher = BraveLauncher::new("/usr/bin/brave", "/tmp/brave");
        let mut profile = BraveProfile::default_profile();
        profile.tor_enabled = true;
        launcher.add_profile(profile).unwrap();

        // Act
        let args = launcher.build_launch_args("Default", None).unwrap();

        // Assert
        assert!(args.contains(&"--tor".to_string()));
    }

    #[test]
    fn test_empty_url_ignored() {
        // Arrange
        let mut launcher = BraveLauncher::new("/usr/bin/brave", "/tmp/brave");
        launcher
            .add_profile(BraveProfile::default_profile())
            .unwrap();

        // Act
        let args = launcher.build_launch_args("Default", Some("  ")).unwrap();

        // Assert
        assert!(!args.iter().any(|a| a.trim().is_empty()));
    }

    #[test]
    fn test_shields_levels() {
        // Arrange / Act
        let standard = ShieldsLevel::Standard;
        let aggressive = ShieldsLevel::Aggressive;

        // Assert
        assert_ne!(standard, aggressive);
    }
}
