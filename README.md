# Aspect Ratio Finder

A Rust utility for finding the closest integer aspect ratio for a given screen resolution.

## Purpose

This program helps find a simple aspect ratio (e.g., 16:9, 4:3) that most closely matches the actual screen resolution. Useful when you need to determine the standard aspect ratio for non-standard resolutions.

## Usage

Modify the `w` and `h` variables in `src/main.rs` to your desired resolution and run:

```bash
cargo run
```

## Example Output

For resolution 7680x4320 (8K):

```
7680x4320
Best aspect ratio     : 16:9 (target: 1.777... find: 1.777...)
Exact match found!
Best aspect ratio 9-10: 16:9 (target: 1.777... find: 1.777...)
Exact match found!
```

## How It Works

The program searches through integer combinations up to 30:30 to find the ratio that minimizes the difference from the target aspect ratio. It also performs a constrained search with height values limited to 9-10 (common for widescreen formats).
