# SigmaOS-qt

Qt cross-platform GUI toolkit integration for SigmaOS

## Overview
- **Category**: `platform`
- **Repository**: [AaryanSinghChauhan09/SigmaOS-qt](https://github.com/AaryanSinghChauhan09/SigmaOS-qt)
- **License**: GPL-3.0-or-later
- **Release Model**: Rolling release (`0.1.0`, no release tags)

## Architecture & Principles
- `#![forbid(unsafe_code)]` enforced
- Structured error handling via `thiserror`
- Deterministic Arrange-Act-Assert unit tests
- Environment-variable configuration only (no hardcoded credentials)

## Commands

```sh
usage: sigmaos-qt <command> [args]
commands:
  info                        detected Qt toolchain
  env                         Qt environment exports
  launch <app> [args...]      run a Qt application
  qmake [args...]             run qmake6 (or qmake)
  tool <name>                 check whether a Qt tool exists
```

Run `sigmaos-qt` with no arguments for usage.

## See Also

- [SigmaOS-system](https://github.com/AaryanSinghChauhan09/SigmaOS-system) — Base system orchestration, process supervision, and resource management
