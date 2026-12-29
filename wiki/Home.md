# SigmaOS-switch_root

switch_root(8)-compatible initramfs handoff tool: moves /dev /proc /sys /run mounts into the new root, MS_MOVE pivot + chroot, recursiveRemove cleanup child, POSIX getopt(+Vh) with literal argv indexing (util-linux switch_root port)

## Overview

`SigmaOS-switch_root` — switch_root(8)-compatible initramfs handoff tool: moves /dev /proc /sys /run mounts into the new root, MS_MOVE pivot + chroot, recursiveRemove cleanup child, POSIX getopt(+Vh) with literal argv indexing (util-linux switch_root port). It follows the fleet-wide
engineering principles: single responsibility, fail-fast errors, secure
defaults, AAA-tested code, and SigmaOS identity only.

## Component Contract

See `COMPONENT.toml` for the machine-readable contract (`provides`,
`depends_on`, maturity). See `AGENTS.md` for agent/contributor rules.

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector and registry
