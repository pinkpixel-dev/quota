use std::ffi::OsStr;

use quota_core::local_paths::provider_home;

/// Sets a process env var for this serialized path test.
///
/// SAFETY: all mutations live in one `#[test]` body, so no parallel test
/// thread observes these changes.
fn set_env(key: &str, value: impl AsRef<OsStr>) {
    unsafe { std::env::set_var(key, value) }
}

/// Clears a process env var for this serialized path test.
///
/// SAFETY: same single-test isolation as [`set_env`].
fn clear_env(key: &str) {
    unsafe { std::env::remove_var(key) }
}

/// These tests mutate process-wide environment variables, so they run in one
/// test function rather than several. Cargo runs tests in threads, and a
/// second test clearing the same variable would race this one.
#[test]
fn resolves_provider_homes_from_the_environment_and_the_default() {
    let var = "QUOTA_TEST_PROVIDER_HOME";

    clear_env(var);
    let default_home = provider_home(var, ".example").expect("home directory");
    assert!(
        default_home.ends_with(".example"),
        "expected the default dot-directory, got {}",
        default_home.display()
    );

    set_env(var, "/tmp/relocated-provider");
    assert_eq!(
        provider_home(var, ".example").expect("override"),
        std::path::PathBuf::from("/tmp/relocated-provider")
    );

    // Shell profiles routinely leave quotes and whitespace on an exported path.
    set_env(var, "  \"/tmp/quoted-provider\"  ");
    assert_eq!(
        provider_home(var, ".example").expect("override"),
        std::path::PathBuf::from("/tmp/quoted-provider")
    );

    set_env(var, "'/tmp/single-quoted'");
    assert_eq!(
        provider_home(var, ".example").expect("override"),
        std::path::PathBuf::from("/tmp/single-quoted")
    );

    // An empty or whitespace-only override is treated as unset rather than as
    // a request to read the filesystem root.
    set_env(var, "   ");
    let fallback = provider_home(var, ".example").expect("home directory");
    assert!(
        fallback.ends_with(".example"),
        "expected the default when the override is blank, got {}",
        fallback.display()
    );

    clear_env(var);
}

#[test]
fn codex_and_grok_credential_paths_end_at_their_auth_files() {
    let codex = quota_core::codex::local::local_credentials_path().expect("codex path");
    let grok = quota_core::grok::local::local_credentials_path().expect("grok path");

    assert!(codex.ends_with("auth.json"), "got {}", codex.display());
    assert!(grok.ends_with("auth.json"), "got {}", grok.display());
    assert_ne!(codex, grok);
}
