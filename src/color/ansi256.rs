use crate::U8Triple;

pub fn convert_ansi256_to_rgb_triple(ansi: u8) -> U8Triple {
    match ansi {
        0 => (0u8, 0u8, 0u8),
        1 => (205u8, 0u8, 0u8),
        2 => (0u8, 205u8, 0u8),
        3 => (205u8, 205u8, 0u8),
        4 => (0u8, 0u8, 205u8),
        5 => (205u8, 0u8, 205u8),
        6 => (0u8, 205u8, 205u8),
        7 => (229u8, 229u8, 229u8),
        8 => (127u8, 127u8, 127u8),
        9 => (255u8, 0u8, 0u8),
        10 => (0u8, 255u8, 0u8),
        11 => (255u8, 255u8, 0u8),
        12 => (0u8, 0u8, 255u8),
        13 => (255u8, 0u8, 255u8),
        14 => (0u8, 255u8, 255u8),
        15 => (255u8, 255u8, 255u8),

        // 6x6x6 Color Cube (16-231)
        16..=231 => {
            let code = ansi - 16u8;
            let r = code / 36u8;
            let g = (code / 6u8) % 6u8;
            let b = code % 6u8;

            // Map the 0-5 range into 0-255.
            // 0 -> 0, 1 -> 51, 2 -> 102, 3 -> 153, 4 -> 204, 5 -> 255
            let map = |val| if val == 0 { 0u8 } else { val * 40u8 + 15u8 };

            (map(r), map(g), map(b))
        }

        // Grayscale Ramp (232-255)
        // 24 steps, starting slightly brighter than black (8) to slightly darker than white (238)
        232..=255 => {
            let level = 8u8 + (ansi - 232u8) * 10u8;
            (level, level, level)
        }
    }
}

fn channel_to_cube_index(v: u8) -> u8 {
    // Midpoints between cube levels [0, 95, 135, 175, 215, 255]
    match v {
        0..=47 => 0,
        48..=114 => 1,
        115..=154 => 2,
        155..=194 => 3,
        195..=234 => 4,
        235..=255 => 5,
    }
}

fn cube_level_value(idx: u8) -> u8 {
    const LEVELS: [u8; 6] = [0, 95, 135, 175, 215, 255];
    LEVELS[idx as usize]
}

fn dist_sq(r1: u8, g1: u8, b1: u8, r2: u8, g2: u8, b2: u8) -> u32 {
    let dr = r1 as i32 - r2 as i32;
    let dg = g1 as i32 - g2 as i32;
    let db = b1 as i32 - b2 as i32;
    (dr * dr + dg * dg + db * db) as u32
}

/// Converts an RGB TrueColor triple into an ANSI 256-color palette index (16..=255).
pub fn rgb_to_ansi256(r: u8, g: u8, b: u8) -> u8 {
    let r_idx = channel_to_cube_index(r);
    let g_idx = channel_to_cube_index(g);
    let b_idx = channel_to_cube_index(b);

    let cube_ansi = 16 + 36 * r_idx + 6 * g_idx + b_idx;
    let cube_dist =
        dist_sq(r, g, b, cube_level_value(r_idx), cube_level_value(g_idx), cube_level_value(b_idx));

    // Grayscale ramp covers 24 shades: 8, 18, 28, ..., 238 -> ANSI 232..=255
    let avg = ((r as u16 + g as u16 + b as u16) / 3) as u8;
    let gray_idx = if avg < 8 {
        0
    } else if avg > 238 {
        23
    } else {
        ((avg as u16 - 8 + 5) / 10).min(23) as u8
    };

    let gray_val = 8 + 10 * gray_idx;
    let gray_ansi = 232 + gray_idx;
    let gray_dist = dist_sq(r, g, b, gray_val, gray_val, gray_val);

    if gray_dist < cube_dist { gray_ansi } else { cube_ansi }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rgb_to_ansi256() {
        assert_eq!(rgb_to_ansi256(0, 0, 0), 16);
        assert_eq!(rgb_to_ansi256(255, 255, 255), 231);
        assert_eq!(rgb_to_ansi256(255, 0, 0), 196);
        assert_eq!(rgb_to_ansi256(0, 255, 0), 46);
        assert_eq!(rgb_to_ansi256(0, 0, 255), 21);
        // Near-mid gray uses the 24-step grayscale ramp (232..=255)
        assert_eq!(rgb_to_ansi256(128, 128, 128), 244);
    }
}
