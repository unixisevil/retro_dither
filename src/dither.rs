use image::{GrayImage, Luma};

const THRESHOLD: u8 = 127;

struct PatternPart {
    dc: i8,
    dr: i8,
    numerator: i8,
    denominator: i8,
}

const ATKINSON: [PatternPart; 6] = [
    PatternPart {
        dc: 1,
        dr: 0,
        numerator: 1,
        denominator: 8,
    },
    PatternPart {
        dc: 2,
        dr: 0,
        numerator: 1,
        denominator: 8,
    },
    PatternPart {
        dc: -1,
        dr: 1,
        numerator: 1,
        denominator: 8,
    },
    PatternPart {
        dc: 0,
        dr: 1,
        numerator: 1,
        denominator: 8,
    },
    PatternPart {
        dc: 1,
        dr: 1,
        numerator: 1,
        denominator: 8,
    },
    PatternPart {
        dc: 0,
        dr: 2,
        numerator: 1,
        denominator: 8,
    },
];

const FLOYD_STEINBERG: [PatternPart; 4] = [
    PatternPart {
        dc: 1,
        dr: 0,
        numerator: 7,
        denominator: 16,
    },
    PatternPart {
        dc: -1,
        dr: 1,
        numerator: 3,
        denominator: 16,
    },
    PatternPart {
        dc: 0,
        dr: 1,
        numerator: 5,
        denominator: 16,
    },
    PatternPart {
        dc: 1,
        dr: 1,
        numerator: 1,
        denominator: 16,
    },
];

// The resolution of img  should be  at most with 576 width and 720 height after resizing
pub fn dither(mut img: GrayImage) -> Vec<u8> {
    let w = img.width();
    let h = img.height();
    let width_usize = usize::try_from(w).unwrap();
    let height_usize = usize::try_from(h).unwrap();
    let mut result: Vec<u8> = vec![0; width_usize * height_usize];
    let diffuse = |x: u32, y: u32, diff: i8, pattern: &[PatternPart], img: &mut GrayImage| {
        let iw = img.width() as i32;
        let ih = img.height() as i32;
        for part in pattern {
            let col = x as i32 + part.dc as i32;
            let row = y as i32 + part.dr as i32;
            if col < 0 || col >= iw || row >= ih {
                continue;
            }
            let current_pixel = img.get_pixel_mut(col as u32, row as u32);
            let error_part = (diff * part.numerator) / part.denominator;
            current_pixel.0[0] = (current_pixel.0[0] as i16 + error_part as i16) as u8;
        }
    };

    for y in 0..h {
        for x in 0..w {
            let Luma([old_pixel]) = *img.get_pixel_mut(x, y);
            let new_pixel = if old_pixel > THRESHOLD { 255 } else { 0 };
            let ux = usize::try_from(x).unwrap();
            let uy = usize::try_from(y).unwrap();
            result[uy * width_usize + ux] = new_pixel;
            let diff = old_pixel as i16 - new_pixel as i16;
            diffuse(x, y, diff as i8, &ATKINSON, &mut img);
        }
    }
    result
}
