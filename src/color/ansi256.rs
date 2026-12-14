use crate::U8Triple;

/// Converts an ANSI 256-color index (`0..=255`) into an `(r, g, b)` RGB triple.
pub fn convert_ansi256_to_rgb_triple(code: u8) -> (u8, u8, u8) {
    // Standard xterm 16-color reference palette (0..=15)
    const SYSTEM_16: [(u8, u8, u8); 16] = [
        (0, 0, 0),       // 0: Black
        (128, 0, 0),     // 1: Red
        (0, 128, 0),     // 2: Green
        (128, 128, 0),   // 3: Yellow
        (0, 0, 128),     // 4: Blue
        (128, 0, 128),   // 5: Magenta
        (0, 128, 128),   // 6: Cyan
        (192, 192, 192), // 7: White (light gray)
        (128, 128, 128), // 8: Bright black (dark gray)
        (255, 0, 0),     // 9: Bright red
        (0, 255, 0),     // 10: Bright green
        (255, 255, 0),   // 11: Bright yellow
        (0, 0, 255),     // 12: Bright blue
        (255, 0, 255),   // 13: Bright magenta
        (0, 255, 255),   // 14: Bright cyan
        (255, 255, 255), // 15: Bright white
    ];

    const CUBE_LEVELS: [u8; 6] = [0, 95, 135, 175, 215, 255];

    match code {
        0..=15 => SYSTEM_16[code as usize],
        16..=231 => {
            let idx = code - 16;
            let r = CUBE_LEVELS[(idx / 36) as usize];
            let g = CUBE_LEVELS[((idx % 36) / 6) as usize];
            let b = CUBE_LEVELS[(idx % 6) as usize];
            (r, g, b)
        }
        232..=255 => {
            let level = 8 + 10 * (code - 232);
            (level, level, level)
        }
    }
}

#[cfg(test)]
mod tests_convert_ansi256_to_rgb_triple {
    use super::*;

    #[test]
    fn test_convert_ansi256_to_rgb_triple() {
        assert_eq!(convert_ansi256_to_rgb_triple(0), (0, 0, 0));
        assert_eq!(convert_ansi256_to_rgb_triple(9), (255, 0, 0));
        assert_eq!(convert_ansi256_to_rgb_triple(16), (0, 0, 0));
        assert_eq!(convert_ansi256_to_rgb_triple(196), (255, 0, 0));
        assert_eq!(convert_ansi256_to_rgb_triple(231), (255, 255, 255));
        assert_eq!(convert_ansi256_to_rgb_triple(232), (8, 8, 8));
        assert_eq!(convert_ansi256_to_rgb_triple(244), (128, 128, 128));
        assert_eq!(convert_ansi256_to_rgb_triple(255), (238, 238, 238));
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
mod tests_rgb_to_ansi {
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
