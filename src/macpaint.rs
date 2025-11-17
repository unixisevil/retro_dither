use chrono::{Local, TimeZone};
use encoding_rs::MACINTOSH;
use std::borrow::Borrow;
use std::cmp::min;
use std::path::Path;

pub const MAX_WIDTH: u32 = 576;
pub const MAX_HEIGHT: u32 = 720;
pub const MACBINARY_LENGTH: u32 = 128;
pub const HEADER_LENGTH: u32 = 512;

// Convert an array of bytes where each byte is 0 or 255
// to an array of bits where each byte that is 0 becomes a 1
// and each byte that is 255 becomes a 0
fn bytes_to_bits(original: &[u8]) -> Vec<u8> {
    let cap_size = original.len().div_ceil(8);
    let mut bits_array = Vec::with_capacity(cap_size);
    for byte_index in (0..original.len()).step_by(8) {
        let mut next_byte = 0;
        for bit_index in 0..8 {
            let next_bit = 1 - (original[byte_index + bit_index] & 1);
            next_byte |= next_bit << (7 - bit_index);
            if byte_index + bit_index + 1 >= original.len() {
                break;
            }
        }
        bits_array.push(next_byte);
    }
    bits_array
}

fn prepare(data: &[u8], width: u32, height: u32) -> Vec<u8> {
    let mut bits_array = Vec::new();
    for row in 0..height {
        let row_start: usize = usize::try_from(row * width).unwrap();
        let row_end: usize = row_start + usize::try_from(width).unwrap();
        bits_array.extend(bytes_to_bits(&data[row_start..row_end]));
        let white_width_bits = vec![0; usize::try_from((MAX_WIDTH - width) / 8).unwrap()];
        bits_array.extend(&white_width_bits);
    }
    let remaining_height_count = usize::try_from(((MAX_HEIGHT - height) * MAX_WIDTH) / 8).unwrap();
    let white_height_bits = vec![0; remaining_height_count];
    bits_array.extend(&white_height_bits);
    bits_array
}

fn run_length_encode(original_data: Vec<u8>) -> Vec<u8> {
    let take_same = |source: &[u8], start: usize| -> usize {
        let mut count = 0;
        while start + count + 1 < source.len() && source[start + count] == source[start + count + 1]
        {
            count += 1
        }
        if count > 0 { count + 1 } else { 0 }
    };
    let mut rle_data = Vec::<u8>::new();
    // Divide data into MAX_WIDTH size boundaries by line
    let step = usize::try_from(MAX_WIDTH).unwrap() / 8;
    for line_start in (0..original_data.len()).step_by(step) {
        let data = &original_data[line_start..min(line_start + step, original_data.len())];
        let mut index = 0;
        while index < data.len() {
            let mut not_same = 0;
            let mut same = take_same(data, index + not_same);
            while same == 0 && index + not_same < data.len() {
                not_same += 1;
                same = take_same(data, index + not_same);
            }
            if not_same > 0 {
                rle_data.push(not_same as u8 - 1);
                rle_data.extend(&data[index..(index + not_same)]);
                index += not_same;
            }
            if same > 0 {
                rle_data.push((257 - same) as u8);
                rle_data.push(data[index]);
                index += same;
            }
        }
    }
    rle_data
}

fn macbinary_header(outfile: &impl AsRef<Path>, datasize: u32) -> Vec<u8> {
    let mut macbinary = vec![0u8; MACBINARY_LENGTH as usize];
    let filename = outfile.as_ref().file_stem().unwrap().to_str().unwrap();
    let filename = if filename.len() > 63 {
        &filename[..63]
    } else {
        filename
    };
    macbinary[1] = filename.len() as u8;

    let (output, _encoding_used, _had_errors) = MACINTOSH.encode(filename);
    macbinary[2..(2 + filename.len())].copy_from_slice(output.borrow());
    let (output, _encoding_used, _had_errors) = MACINTOSH.encode("PNTG");
    macbinary[65..69].copy_from_slice(output.borrow());

    let (output, _encoding_used, _had_errors) = MACINTOSH.encode("MPNT");
    macbinary[69..73].copy_from_slice(output.borrow());
    macbinary[83..87].copy_from_slice(&datasize.to_be_bytes());

    let seconds_since_mac_epoch = || {
        let mac_epoch = Local.with_ymd_and_hms(1904, 1, 1, 0, 0, 0).unwrap();
        let now = Local::now();
        now.signed_duration_since(mac_epoch).num_seconds() as u32
    };
    let ts = seconds_since_mac_epoch();

    macbinary[91..95].copy_from_slice(&ts.to_be_bytes());
    macbinary[95..99].copy_from_slice(&ts.to_be_bytes());
    macbinary
}

pub fn write_macpaint_file(
    data: &[u8],
    outfile: impl AsRef<Path>,
    width: u32,
    height: u32,
) -> std::io::Result<()> {
    let bits_array = prepare(data, width, height);
    let rle = run_length_encode(bits_array);
    let n = usize::try_from(HEADER_LENGTH).unwrap();
    let datasize = rle.len() + n;
    let mut output = macbinary_header(&outfile, datasize as u32);
    output.extend(std::iter::repeat_n(0, n));
    output.extend(&rle);
    output[MACBINARY_LENGTH as usize + 3] = 2;
    let padding = 128 - (datasize % 128);
    if padding > 0 {
        output.extend(std::iter::repeat_n(0, padding));
    }
    let mut final_path = outfile.as_ref().to_owned();
    final_path.set_extension("bin");
    std::fs::write(final_path, output)
}

#[test]
fn test_apple_rle_example() {
    let unpacked: Vec<u8> = vec![
        0xAA, 0xAA, 0xAA, 0x80, 0x00, 0x2A, 0xAA, 0xAA, 0xAA, 0xAA, 0x80, 0x00, 0x2A, 0x22, 0xAA,
        0xAA, 0xAA, 0xAA, 0xAA, 0xAA, 0xAA, 0xAA, 0xAA, 0xAA,
    ];
    let packed = run_length_encode(unpacked);
    // dbg!(&packed);
    let expected: Vec<u8> = vec![
        0xFE, 0xAA, 0x02, 0x80, 0x00, 0x2A, 0xFD, 0xAA, 0x03, 0x80, 0x00, 0x2A, 0x22, 0xF7, 0xAA,
    ];
    assert_eq!(expected, packed);
}

#[test]
fn test_longer_rle() {
    let unpacked: Vec<u8> = vec![0x55, 0x55, 0xBB, 0xBB, 0x55, 0xBB, 0xBB, 0x55];
    let packed = run_length_encode(unpacked);
    let expected: Vec<u8> = vec![0xFF, 0x55, 0xFF, 0xBB, 0x00, 0x55, 0xFF, 0xBB, 0x00, 0x55];
    assert_eq!(expected, packed);
}

#[test]
fn test_simple_literal() {
    let unpacked: Vec<u8> = vec![0x00, 0x01, 0x02, 0x03, 0x04];
    let packed = run_length_encode(unpacked);
    let expected: Vec<u8> = vec![0x04, 0x00, 0x01, 0x02, 0x03, 0x04];
    assert_eq!(expected, packed);
}

#[test]
fn test_simple_literal2() {
    let unpacked: Vec<u8> = vec![0x00];
    let packed = run_length_encode(unpacked);
    let expected: Vec<u8> = vec![0x00, 0x00];
    assert_eq!(expected, packed);
}

#[test]
fn test_simple_same() {
    let unpacked: Vec<u8> = vec![0x11, 0x11, 0x11, 0x11];
    let packed = run_length_encode(unpacked);
    let expected: Vec<u8> = vec![0xFD, 0x11];
    assert_eq!(expected, packed);
}

#[test]
fn test_simple_same2() {
    let unpacked: Vec<u8> = vec![0x11, 0x11, 0x11, 0x11, 0x22, 0x22, 0x22, 0x22];
    let packed = run_length_encode(unpacked);
    let expected: Vec<u8> = vec![0xFD, 0x11, 0xFD, 0x22];
    assert_eq!(expected, packed);
}
