# DSA in Rust

One folder per day, one file per problem. Every file runs on its own, so a mistake in one never blocks another.

```text
dsa\
  day-001\
    src\bin\
      smallest_gap.rs        the example
      contains_duplicate.rs  a problem
  day-002\
    src\bin\
```

| File | Use it for |
|---|---|
| [ROADMAP.md](ROADMAP.md) | The 126-day course and tonight's problems |
| [PATTERNS.md](PATTERNS.md) | How to guess which technique a problem needs |
| [PROGRESS.md](PROGRESS.md) | Where you are and which old problems are due |

Run these from `D:\Rust\learning\dsa`.

## Run one problem

```powershell
cargo run -p day-001 --bin smallest_gap
```

## Test one problem

```powershell
cargo test -p day-001 --bin contains_duplicate
```

## Add a problem

Create a new `.rs` file with a `main` function in that day's `src\bin` folder. Cargo finds it by itself.

## Start a new day

```powershell
cargo new --vcs none day-002
```

Then create the folder `day-002\src\bin`, put the problems there, and delete the `day-002\src\main.rs` that Cargo made.
