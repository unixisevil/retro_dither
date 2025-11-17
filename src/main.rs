use clap::Parser;
use image::{DynamicImage, GrayImage, ImageReader};
use std::path::PathBuf;

mod macpaint;
use crate::macpaint::{MAX_HEIGHT, MAX_WIDTH, write_macpaint_file};

mod dither;
use crate::dither::dither;

#[derive(Debug, Parser)]
#[command(author, version, about)]
struct Args {
    /// Input Image file
    #[arg(required(true))]
    image_file: PathBuf,

    /// Resulting MacPaint file
    #[arg(required(true))]
    output_file: PathBuf,

    /// Create an output gif as well
    #[arg(short('g'), long("gif"))]
    gif: bool,
}

fn prepare(mut img: DynamicImage) -> DynamicImage {
    if img.width() > MAX_WIDTH || img.height() > MAX_HEIGHT {
        let desired_ratio = MAX_WIDTH as f32 / MAX_HEIGHT as f32;
        let img_width = img.width() as f32;
        let img_height = img.height() as f32;
        let ratio = img_width / img_height;
        let (nw, nh) = if ratio >= desired_ratio {
            (
                MAX_WIDTH,
                (img_height * (MAX_WIDTH as f32 / img_width)) as u32,
            )
        } else {
            (
                (img_width * (MAX_HEIGHT as f32 / img_height)) as u32,
                MAX_HEIGHT,
            )
        };
        img = img.resize_to_fill(nw, nh, image::imageops::Lanczos3);
    }
    img.grayscale()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    let img = ImageReader::open(&args.image_file)?.decode()?;
    let grey_img = prepare(img).into_luma8();
    let w = grey_img.width();
    let h = grey_img.height();
    let dithered_data = dither(grey_img);

    write_macpaint_file(&dithered_data, &args.output_file, w, h)?;
    if args.gif {
        let gray_img = GrayImage::from_raw(w, h, dithered_data).unwrap();
        let gif_img = DynamicImage::ImageLuma8(gray_img).to_rgb8();
        let mut gif_file = args.output_file;
        gif_file.set_extension("gif");
        gif_img.save(gif_file)?;
    }
    Ok(())
}
