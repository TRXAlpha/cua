// SPDX-License-Identifier: FSL-1.1-MIT
// Copyright (c) 2026 Cua AI, Inc.

//! The `tailscale` program the tailnet identity runs.

#![cfg(unix)]

use std::os::unix::fs::PermissionsExt;

/// The macOS app's binary starts the GUI, prints a message and exits 0 when a
/// background service runs it without `TAILSCALE_BE_CLI`. Its own test binary,
/// because it sets process-wide variables.
#[test]
fn whois_asks_the_app_binary_to_act_as_the_cli() {
    let dir = tempfile::tempdir().unwrap();
    let bin = dir.path().join("Tailscale");
    std::fs::write(
        &bin,
        r#"#!/bin/sh
if [ -z "$TAILSCALE_BE_CLI" ]; then
  echo 'The Tailscale GUI failed to start: Cannot run Tailscale GUI.'
  exit 0
fi
echo '{"Node":{},"UserProfile":{"LoginName":"alice@example.com","DisplayName":"Alice"}}'
"#,
    )
    .unwrap();
    std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();
    std::env::remove_var("TAILSCALE_BE_CLI");
    std::env::set_var("CUA_TAILSCALE_BIN", &bin);

    let who = cua_spacesd_server::tailnet::whois("100.101.1.1:50000".parse().unwrap());

    assert_eq!(who.map(|w| w.login).as_deref(), Some("alice@example.com"));
}
