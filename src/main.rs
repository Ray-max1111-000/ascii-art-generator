use image::{ImageReader, GenericImageView, imageops::FilterType};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: ascii_image <path-to-image>");
        return;
    }

    // Load the image
    let img = ImageReader::open(&args[1])
        .expect("Failed to open image")
        .decode()
        .expect("Failed to decode image");

    // Resize for ASCII
    let (w, h) = img.dimensions();
    let new_width = 160;
    let char_aspect = 0.45; // ASCII character height/width ratio
    let new_height = ((h as f32 * char_aspect) * (new_width as f32 / w as f32)) as u32;

    let resized = image::imageops::resize(
        &img,
        new_width,
        new_height,
        FilterType::Lanczos3,
    );
    //algorithm ramps
    //working
    //let ramp = "@$B%8&WM#*oahkbdpqwmZ0QLCJUYXzcvunxrjft/\\|(){}[]?-_+~<>i!lI;:,\"^`'. ";
    //working
    let ramp = "@#S%?*+;:,. ";
    //not working
    //let ramp = "█▓▒░ ";
    //not working
    //let ramp = "Ñ@#W$9876543210?!abc;:+=-,._ ";


    let gamma = 1.8;
    let contrast = 1.25;

    for y in 0..resized.height() {
        for x in 0..resized.width() {
            let px = resized.get_pixel(x, y);

            // Get RGB
            let r = px[0];
            let g = px[1];
            let b = px[2];

            // Compute brightness for ASCII
            let lum = (0.299 * r as f32 + 0.587 * g as f32 + 0.114 * b as f32) / 255.0;

            // Gamma + contrast correction
            let mut v = lum.powf(gamma);
            v = ((v - 0.5) * contrast + 0.5).clamp(0.0, 1.0);

            // Pick ASCII char
            let idx = (v * (ramp.len() - 1) as f32) as usize;
            let ch = ramp.chars().nth(idx).unwrap();

            // Print colored character
            print!("\x1b[38;2;{};{};{}m{}\x1b[0m", r, g, b, ch);
        }
        println!();
    }
}
