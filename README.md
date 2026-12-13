# Advent of Code

My solutions to https://adventofcode.com

## Usage

### Getting solution for a day

First, put the input for a problem in `inputs/YYYY/dXX.txt`, e.g. put day 1 from year 2024 in `inputs/2024/d01.txt`.

Then, run a specific day like this:

```bash
cargo run --release 2024 20  # release mode can be significantly faster
```

### Create skeleton code for new day

To create the skeleton code (copied from [template.rs](template.rs)), and update the year's `lib.rs` to import the new day's code and publish it's `Problem` implementation, run something like this:

```bash
cargo run new 2024 20
```

### Verify expected outputs

Verify that outputs match their expected values for all days like this:

```bash
cargo run --release verify
```

It outputs the status of each day and the slowest 5 runtimes:

```
                       1 1 1 1 1 1 1 1 1 1 2 2 2 2 2 2
     1 2 3 4 5 6 7 8 9 0 1 2 3 4 5 6 7 8 9 0 1 2 3 4 5
2023 | | | | | | | | | | | | | | | | | | | | | | | | |
2024 | | | | | | | | | | | | | | | | | | | | | | | | |
2025 | | | | | | | | | | | |
2026 | | | | | | | | | | | |

Slowest runtimes:
y2023 d23 took 4.290s to run (0.0071s + 4.2831s).
y2023 d21 took 2.282s to run (0.0149s + 2.2669s).
y2023 d25 took 1.598s to run (1.5981s + 0.0000s).
y2025 d10 took 0.944s to run (0.0030s + 0.9408s).
y2026 d10 took 0.622s to run (0.0005s + 0.6210s).
```

### Run unit tests

There's not many unit tests, but they can be run with

```bash
cargo test
# Or if you just want to run tests for one year
cargo test -p y2025
```

## File organization

```bash
├── cli          # CLI runner
├── crates
│   ├── shared   # Traits shared between all crates
│   ├── y2023    # Solutions for year 2023
│   ├── y2024    # Solutions for year 2024
│   ├── y2025    # Solutions for year 2025
│   └── y2026    # Solutions for year 2026
├── inputs
│   ├── 2023     # Put your 2023 inputs here
│   ├── 2024     # Put your 2024 inputs here
│   ├── 2025     # Put your 2025 inputs here
│   └── 2026     # Put your 2026 inputs here
└── template.rs  # Template file used as skeleton code for new day
```
