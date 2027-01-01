# STATUS — SigmaOS-switch_root

SigmaOS component: switch_root — switch to new root directory and start init (util-linux port)

## Verification

- `cargo test`, `cargo clippy --all-targets -- -D warnings`, and
  `cargo fmt --check` run in CI (`component-ci`).
- See the latest workflow run for current results.

## See Also

- `COMPONENT.toml` — component contract
- `AGENTS.md` — agent rules
- `tools-sigmaos.sh` — build/test/run/check entry point

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `implemented`
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
