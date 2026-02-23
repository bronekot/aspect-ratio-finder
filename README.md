# Aspect Ratio Finder

A Rust utility for finding the closest integer aspect ratio for a given screen resolution.

## Purpose

This program helps find a simple aspect ratio (e.g., 16:9, 4:3) that most closely matches the actual screen resolution. Useful when you need to determine the standard aspect ratio for non-standard resolutions.

## Usage

### With command-line arguments

```bash
aspect-ratio-finder 1920 1080
aspect-ratio-finder 1920x1080
aspect-ratio-finder 2560X1080
```

### Interactive mode

Run without arguments to enter resolution interactively:

```bash
aspect-ratio-finder
Enter resolution (e.g. 1920x1080): 1920x1080
```

Supported input formats: `1920x1080`, `1920X1080`, `1920:1080`, `1920 1080`.

### With cargo

```bash
cargo run -- 1920 1080
cargo run -- 1920x1080
cargo run               # interactive mode
```

## Example Output

For resolution 1920x1080 (Full HD):

```
Resolution: 1920x1080
Best aspect ratio     : 16:9 (target: 1.7777778 found: 1.7777778)
Exact match found!
Best aspect ratio 9-10: 16:9 (target: 1.7777778 found: 1.7777778)
Exact match found!
```

## How It Works

The program searches through integer combinations up to 30:30 to find the ratio that minimizes the difference from the target aspect ratio. It also performs a constrained search with height values limited to 9-10 (common for widescreen formats).
