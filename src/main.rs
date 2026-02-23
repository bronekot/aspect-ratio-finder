use std::io::{self, Write};
use std::ops::RangeInclusive;
use std::process;

fn parse_resolution(input: &str) -> Option<(u32, u32)> {
    let parts: Vec<&str> = input
        .splitn(2, |c| c == 'x' || c == 'X' || c == ':')
        .collect();

    let parts = if parts.len() != 2 {
        input.split_whitespace().collect::<Vec<&str>>()
    } else {
        parts
    };

    if parts.len() != 2 {
        return None;
    }

    let w = parts[0].trim().parse::<u32>().ok()?;
    let h = parts[1].trim().parse::<u32>().ok()?;

    if w == 0 || h == 0 {
        return None;
    }

    Some((w, h))
}

fn get_resolution_from_args() -> Option<(u32, u32)> {
    let args: Vec<String> = std::env::args().skip(1).collect();

    match args.len() {
        1 => parse_resolution(&args[0]),
        2 => {
            let w = args[0].parse::<u32>().ok()?;
            let h = args[1].parse::<u32>().ok()?;
            if w == 0 || h == 0 {
                return None;
            }
            Some((w, h))
        }
        _ => None,
    }
}

fn prompt_resolution() -> (u32, u32) {
    loop {
        print!("Enter resolution (e.g. 1920x1080): ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        if io::stdin().read_line(&mut input).is_err() {
            eprintln!("Error: failed to read input.");
            process::exit(1);
        }

        let input = input.trim();
        if input.is_empty() {
            continue;
        }

        match parse_resolution(input) {
            Some(res) => return res,
            None => {
                eprintln!(
                    "Invalid format. Use: 1920x1080, 1920:1080, or 1920 1080 (positive integers)."
                );
            }
        }
    }
}

struct AspectRatio {
    w: u32,
    h: u32,
    exact: bool,
}

fn find_best_ratio(
    target: f32,
    w_range: RangeInclusive<u32>,
    h_range: RangeInclusive<u32>,
) -> AspectRatio {
    let mut best = (1u32, 1u32);
    let mut best_diff = f32::MAX;

    for aw in w_range {
        for ah in h_range.clone() {
            let diff = (aw as f32 / ah as f32 - target).abs();
            if diff < best_diff {
                best_diff = diff;
                best = (aw, ah);
            }
        }
    }

    AspectRatio {
        w: best.0,
        h: best.1,
        exact: best.0 as f32 / best.1 as f32 == target,
    }
}

fn print_result(label: &str, res: &AspectRatio, target: f32) {
    let found = res.w as f32 / res.h as f32;
    println!(
        "{label}: {}:{} (target: {target} found: {found})",
        res.w, res.h
    );
    if res.exact {
        println!("Exact match found!");
    }
}

fn print_usage() {
    eprintln!("Usage:");
    eprintln!("  aspect-ratio-finder <width> <height>");
    eprintln!("  aspect-ratio-finder <width>x<height>");
    eprintln!("  aspect-ratio-finder              (interactive mode)");
}

fn main() {
    let args_count = std::env::args().len();

    let (w, h) = if args_count == 1 {
        prompt_resolution()
    } else {
        match get_resolution_from_args() {
            Some(res) => res,
            None => {
                eprintln!("Error: invalid arguments.\n");
                print_usage();
                process::exit(1);
            }
        }
    };

    println!("Resolution: {w}x{h}");

    let target = w as f32 / h as f32;
    let max = 30;

    let unconstrained = find_best_ratio(target, 1..=max, 1..=max);
    print_result("Best aspect ratio     ", &unconstrained, target);

    let constrained = find_best_ratio(target, 1..=max, 9..=10);
    print_result("Best aspect ratio 9-10", &constrained, target);
}
