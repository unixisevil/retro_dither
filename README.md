# RetroDither

Porting this code from [here](https://github.com/davecom/ComputerScienceFromScratch?tab=readme-ov-file#retrodither-chapter-3) to Rust to become familiar with the [image crate](https://docs.rs/image/latest/image/).

It transforms a picture [like this](https://en.wikipedia.org/wiki/H._P._Lovecraft#/media/File:H._P._Lovecraft,_June_1934.jpg)  to something like this:

![Lovecraft](lovecraft.gif)

# Usage

```bash
Usage: retro_dither [OPTIONS] <IMAGE_FILE> <OUTPUT_FILE>

Arguments:
  <IMAGE_FILE>   Input Image file
  <OUTPUT_FILE>  Resulting MacPaint file

Options:
  -g, --gif      Create an output gif as well
  -h, --help     Print help
  -V, --version  Print version
```
