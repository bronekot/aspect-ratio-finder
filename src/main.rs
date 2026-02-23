fn main() {
    let (w, h) = (7680, 4320);
    println!("{}x{}", w, h);

    let target_aspect_ratio = w as f32 / h as f32;

    // maximum side
    let max_aspect_ratio = 30;

    let mut best_aspect_ratio: (u32, u32) = (1, 1);
    let mut best_diff = 100.;
    for aspect_ratio_w in 1..=max_aspect_ratio {
        for aspect_ratio_h in 1..=max_aspect_ratio {
            let aspect_ratio = aspect_ratio_w as f32 / aspect_ratio_h as f32;
            let diff = (aspect_ratio - target_aspect_ratio).abs();
            if diff < best_diff {
                best_diff = diff;
                best_aspect_ratio = (aspect_ratio_w, aspect_ratio_h);
            }
        }
    }

    println!(
        "Best aspect ratio     : {}:{} (target: {} find: {})",
        best_aspect_ratio.0,
        best_aspect_ratio.1,
        target_aspect_ratio,
        best_aspect_ratio.0 as f32 / best_aspect_ratio.1 as f32
    );
    if best_aspect_ratio.0 as f32 / best_aspect_ratio.1 as f32 == target_aspect_ratio {
        println!("Exact match found!");
    }

    let mut best_aspect_ratio: (u32, u32) = (1, 1);
    let mut best_diff = 100.;
    for aspect_ratio_w in 1..=max_aspect_ratio {
        for aspect_ratio_h in 9..=10 {
            let aspect_ratio = aspect_ratio_w as f32 / aspect_ratio_h as f32;
            let diff = (aspect_ratio - target_aspect_ratio).abs();
            if diff < best_diff {
                best_diff = diff;
                best_aspect_ratio = (aspect_ratio_w, aspect_ratio_h);
            }
        }
    }

    println!(
        "Best aspect ratio 9-10: {}:{} (target: {} find: {})",
        best_aspect_ratio.0,
        best_aspect_ratio.1,
        target_aspect_ratio,
        best_aspect_ratio.0 as f32 / best_aspect_ratio.1 as f32
    );
    if best_aspect_ratio.0 as f32 / best_aspect_ratio.1 as f32 == target_aspect_ratio {
        println!("Exact match found!");
    }
}
