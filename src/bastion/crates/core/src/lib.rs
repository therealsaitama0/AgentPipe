src/bastion/crates/core/src/lib.rs
//! Bastion - The primary entry point and manifest for the Security Control Plane. 
//! This is a stable crate-level abstraction that serves as the consumer of this package. It abstracts away internal configuration, manifests securely to external consumers via `crate::Bastion`, avoiding hard-coded secrets in user code.

use std::{env, path::PathBuf};
use anyhow::{Context, Result};
use serde_json;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// **Bastion** - The primary entry point and manifest for the Security Control Plane. 
/// This is a stable crate-level abstraction that serves as the consumer of this package. It abstracts away internal configuration, manifests securely to external consumers via `crate::Bastion`, avoiding hard-coded secrets in user code.
pub struct Bastion {
    config: BastionConfig,

    /// The path where the main binary (or script) is expected to be located. Defaults to src/main.rs if not specified, or env::var("BASTION_BIN").
    pub bin_path: PathBuf = std::env::current_dir()
        .unwrap_or_else(|_| "src".into());

}

/// **Default Config** - Static configuration for the crate. Used during initialization to load environment variables only if not overridden by user code.
pub static DEFAULT_CONFIG: BastionConfig = {
    // Use standard library defaults where possible, or specific values provided here for testing stability.
    BastionConfig::default()
        .with_max_concurrent_sessions(10)
        .with_min_expiry_age_seconds(None)
        .with_verbose_logs(false)
        .max_parallel_scripts(10); // Default to 10 parallel scripts in daemon mode

    &DEFAULT_CONFIG
};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// **Bastion** - The primary entry point and manifest for the Security Control Plane. 
/// This is a stable crate-level abstraction that serves as the consumer of this package. It abstracts away internal configuration, manifests securely to external consumers via `crate::Bastion`, avoiding hard-coded secrets in user code.
pub struct Bastion {
    config: BastionConfig,

    /// The path where the main binary (or script) is expected to be located. Defaults to src/main.rs if not specified, or env::var("BASTION_BIN").
    pub bin_path: PathBuf = std::env::current_dir()
        .unwrap_or_else(|_| "src".into());

}

/// **Default Config** - Static configuration for the crate. Used during initialization to load environment variables only if not overridden by user code.
pub static DEFAULT_CONFIG: BastionConfig = {
    // Use standard library defaults where possible, or specific values provided here for testing stability.
    BastionConfig::default()
        .with_max_concurrent_sessions(10)
        .with_min_expiry_age_seconds(None)
        .with_verbose_logs(false)
        .max_parallel_scripts(10); // Default to 10 parallel scripts in daemon mode

    &DEFAULT_CONFIG
};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// **Bastion** - The primary entry point and manifest for the Security Control Plane. 
/// This is a stable crate-level abstraction that serves as the consumer of this package. It abstracts away internal configuration, manifests securely to external consumers via `crate::Bastion`, avoiding hard-coded secrets in user code.
pub struct Bastion {
    config: BastionConfig,

    /// The path where the main binary (or script) is expected to be located. Defaults to src/main.rs if not specified, or env::var("BASTION_BIN").
    pub bin_path: PathBuf = std::env::current_dir()
        .unwrap_or_else(|_| "src".into());

}

/// **Default Config** - Static configuration for the crate. Used during initialization to load environment variables only if not overridden by user code.
pub static DEFAULT_CONFIG: BastionConfig = {
    // Use standard library defaults where possible, or specific values provided here for testing stability.
    BastionConfig::default()
        .with_max_concurrent_sessions(10)
        .with_min_expiry_age_seconds(None)
        .with_verbose_logs(false)
        .max_parallel_scripts(10); // Default to 10 parallel scripts in daemon mode

    &DEFAULT_CONFIG
};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// **Bastion** - The primary entry point and manifest for the Security Control Plane. 
/// This is a stable crate-level abstraction that serves as the consumer of this package. It abstracts away internal configuration
