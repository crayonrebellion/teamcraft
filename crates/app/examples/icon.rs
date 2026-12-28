//! Makes the small icons from the large picture `crates/app/assets/icon.png`.
//!
//! Usage: `cargo run -p glimmerdeep --example icon`
//! It writes `icon.ico` for Windows and `window.png` for the window. The script `packaging/macos/build.sh` makes the icon of the Mac app.

use image::imageops::{FilterType, crop_imm, resize};
use image::{ImageFormat, RgbaImage};
use std::io::Cursor;
use std::path::Path;

/// The size of the picture without the empty border that Apple recommends. The large picture has the size 1024.
const INNER: u32 = 824;

fn main() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    let icon = image::open(folder.join("icon.png")).expect("The large picture exists.").into_rgba8();
    let border = (icon.width() - INNER) / 2;
    // Windows and Linux do not use the empty border of a Mac icon.
    let full = crop_imm(&icon, border, border, INNER, INNER).to_image();
    std::fs::write(folder.join("icon.ico"), ico(&full)).expect("The folder accepts files.");
    resize(&full, 256, 256, FilterType::Lanczos3).save(folder.join("window.png")).expect("The folder accepts files.");
    println!("Wrote the icons to {}", folder.display());
}

/// An icon file of Windows contains one PNG picture for each size.
fn ico(picture: &RgbaImage) -> Vec<u8> {
    let sizes = [16u32, 24, 32, 48, 64, 128, 256];
    let pictures = sizes.map(|size| {
        let mut bytes = Cursor::new(vec![]);
        resize(picture, size, size, FilterType::Lanczos3).write_to(&mut bytes, ImageFormat::Png).expect("The memory accepts a picture.");
        bytes.into_inner()
    });
    let mut file = vec![0, 0, 1, 0, sizes.len() as u8, 0];
    let mut offset = 6 + 16 * sizes.len();
    for (size, picture) in sizes.iter().zip(&pictures) {
        // The value 0 means 256.
        file.extend([*size as u8, *size as u8, 0, 0, 1, 0, 32, 0]);
        file.extend((picture.len() as u32).to_le_bytes());
        file.extend((offset as u32).to_le_bytes());
        offset += picture.len();
    }
    pictures.iter().for_each(|picture| file.extend(picture));
    file
}
