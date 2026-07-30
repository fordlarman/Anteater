# Anteater

╰─ macOS malware (basic) static analysis tool

## Project Structure
  * `src/` - Main source code layout.
  * `modules/` - Internal application modules.
  * `tests/` - Integration test suites.
  * `benches/` - Benchmark suites.
  * `docs/` - Project documentation and assets.

## Getting Started

### Prerequisites
  Ensure you have the Rust toolchain installed.

### Running the Project
  ```bash
  cargo build
  cargo run
  ```

## Program Pipeline
```
                  ┌──────────────────────┐
                  │   User Inputs Path   │
                  └──────────┬───────────┘
                             ▼
                  ┌──────────────────────┐
                  │ 1. Sanity & Hashes   │
                  └──────────┬───────────┘
                             ▼
                  ┌──────────────────────┐
                  │ 2. Magic Byte Check  │
                  └──────────┬───────────┘
                             │
            ┌────────────────┴────────────────┐
            ▼                                 ▼
   [ Known macOS Format ]            [ Unknown Format ]
            │                                 │
            ▼                                 ▼
┌───────────────────────┐         ┌───────────────────────┐
│ 3. Signatures & TCC   │         │ Alternative:          │
├───────────────────────┤         │ Deep ASCII/Unicode    │
│ 4. Extract Load Cmds  │         │ String Search &       │
│    (Dylibs/RPATHs)    │         │ Block Hex Dump        │
└───────────┬───────────┘         └───────────┬───────────┘
            │                                 │
            └────────────────┬────────────────┘
                             ▼
                  ┌──────────────────────┐
                  │ 5. Report Generation │
                  └──────────────────────┘
```

*This project is an opportunity for me to implement my rust learning (No AI used for coding). All mistakes are my own.*
