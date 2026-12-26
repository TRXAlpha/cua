// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Cua AI, Inc.

//! The `tailscale` program `cua host setup --tailnet` runs.

#![cfg(unix)]

use std::os::unix::fs::PermissionsExt;

/// The macOS app's binary starts the GUI, prints a message and exits 0 when it
/// runs without a terminal's environment or `TAILSCALE_BE_CLI`. Its own test
/// binary, because it sets process-wide variables.
#[test]
fn the_app_binary_is_asked_to_act_as_the_cli() {
    let dir = tempfile::tempdir().unwrap();
    let bin = dir.path().join("tailscale");
    std::fs::write(
        &bin,
        r#"#!/bin/sh
if [ -z "$TAILSCALE_BE_CLI" ]; then
  echo 'The Tailscale GUI failed to start: Cannot run Tailscale GUI.'
  exit 0
fi
case "$1" in
  ip) echo 100.101.1.1 ;;
  status) echo '{"Self":{"UserID":1},"User":{"1":{"LoginName":"alice@example.com"}}}' ;;
esac
"#,
    )
    .unwrap();
    std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();
    // SAFETY: the only test in this binary, so no other thread reads the
    // environment while it changes.
    unsafe {
        std::env::remove_var("TAILSCALE_BE_CLI");
        std::env::set_var("PATH", dir.path());
    }

    assert_eq!(
        cua_host::direct::tailscale_ip(),
        Some("100.101.1.1".parse().unwrap())
    );
    assert_eq!(
        cua_host::direct::tailnet_login().as_deref(),
        Some("alice@example.com")
    );
}
