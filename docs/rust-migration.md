# Rust migration

Status: proposed implementation sequence, selected 2026-12-25. The Python implementation remains in place. This experimental branch is not approved for vehicle deployment.

## Scope

Gradually migrate the driver kiosk, backend API, and master server to Rust. Keep the existing Firebase identity and cloud data integration until a separately approved change. Audit actual source and database usage; the existing README may be outdated.

## Initial workspace

- `crates/navigation-core`: GPS validation, speed and direction helpers (initial code).
- Proposed driver: Tauri + React/JavaScript + MapLibre, designed for 1024 × 600.
- Proposed backend: Axum + Tokio, with verified Firebase ID tokens and server-side authorization.
- Proposed master server: Rust device management, signed releases and route distribution.
- Proposed local storage: SQLite; signed/versioned offline map and route packages.

## Milestones

1. Inspect the Python API, authentication, data model and deployment scripts. Record tests and API contracts before changing them.
2. Build a deterministic GPS simulator and driver navigation cursor. Do not confuse simulated or stale data with live GPS. Test stationary, missing and inaccurate readings.
3. Add offline maps, approved route playback, voice guidance and road matching; use district-approved stops and vehicle constraints. Never automatically approve new stops or unsafe detours.
4. Replace API functions incrementally with Axum, matching verified authentication, role and device policies. Use Firebase emulator/staging; no production credentials on kiosks or in the repo.
5. Implement the master-server/device agent, signed updates and rollback; retain the 9 PM Eastern maintenance preference but never update an active route.
6. Benchmark ARM64 on Raspberry Pi 5 and perform supervised district-approved pilot tests before deployment.

## Initial verification

```sh
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

The initial environment did not have Cargo installed; tests have been authored but not run. Current Python functionality must remain available until parity, deployment readiness and rollback have been verified. No real student data should be used in development fixtures.
