# Richer `get_room_info` -- 2026-12-27

Date: 2026-12-27

This file records the local `get_room_info` change.
The user asked to start richer room state and the encrypted file-wake proof together.
The tool surface stays at 32 names.
`Cargo.toml` stays at `0.5.0`.
No binary was deployed.
No git tag was created.
No repo was pushed.

## Change

`get_room_info` still returns name, room id, alias, topic, member count, and encryption.
It now also returns:

- join rule
- history visibility
- this account's power level
- users default, events default, and state default
- invite, kick, ban, and redact thresholds

A missing join rule, history visibility, or power-level event prints `unknown`.
The call stays read-only.

## Verification

`cargo fmt --all --check` passed.
`cargo test` and `cargo test --features e2ee` passed.
`cargo clippy --all-targets -- -D warnings` passed for the default build and `--features e2ee`.
`tests/integration_tests.rs` `test_get_room_info` now asserts join rule `invite`, history visibility `invited`, this account `100`, users default `0`, invite `0`, and kick `50`.

## Still true after the change

The fleet still runs the 008 binary `ca713eeb5ae5f5cc343d75e7447796ba1439718e1818f28866e6b20f3e396289`.
That live `get_room_info` still returns the earlier six fields.
The new fields are in the local tree only.
