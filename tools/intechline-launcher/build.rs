use std::{env, fs::File, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=../../assets/intechline-logo.png");

    // Bundle the website's Rubik typeface for consistent offline rendering.
    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR is missing"));
    let rubik_path = out_dir.join("Rubik.ttf");
    let rubik_url = "https://raw.githubusercontent.com/google/fonts/main/ofl/rubik/Rubik%5Bwght%5D.ttf";
    let download = Command::new("curl")
        .args(["--fail", "--location", "--silent", "--show-error", "--retry", "3", "--retry-all-errors", rubik_url, "--output"])
        .arg(&rubik_path)
        .status()
        .expect("curl is required to download the Rubik typeface during build");
    if !download.success() {
        panic!("cannot download the Rubik typeface");
    }

    #[cfg(target_os = "windows")]
    {
        let source = include_bytes!("../../assets/intechline-logo.png");
        let decoded = image::load_from_memory(source).expect("cannot decode Intechline logo");
        let source = decoded.to_rgba8();
        let (source_width, source_height) = source.dimensions();

        let mut icon_dir = ico::IconDir::new(ico::ResourceType::Icon);
        for size in [16u32, 32, 48, 256] {
            let scale = (size as f32 / source_width as f32)
                .min(size as f32 / source_height as f32);
            let width = (source_width as f32 * scale).round().max(1.0) as u32;
            let height = (source_height as f32 * scale).round().max(1.0) as u32;
            let resized = image::imageops::resize(
                &source,
                width,
                height,
                image::imageops::FilterType::Lanczos3,
            );
            let mut canvas = image::RgbaImage::new(size, size);
            image::imageops::overlay(
                &mut canvas,
                &resized,
                ((size - width) / 2) as i64,
                ((size - height) / 2) as i64,
            );
            let icon_image = ico::IconImage::from_rgba_data(size, size, canvas.into_raw());
            let entry = ico::IconDirEntry::encode(&icon_image).expect("cannot encode Intechline ICO");
            icon_dir.add_entry(entry);
        }

        let icon_path = out_dir.join("intechline.ico");
        let mut icon_file = File::create(&icon_path).expect("cannot create icon file");
        icon_dir.write(&mut icon_file).expect("cannot write icon file");

        let mut resource = winres::WindowsResource::new();
        resource.set_icon(icon_path.to_str().expect("invalid icon path"));
        resource.set("FileDescription", "Интехлайн — запуск сайта");
        resource.set("ProductName", "Интехлайн");
        resource.set("CompanyName", "Интехлайн");
        resource.set("Comments", "Автор: MChuvilevM");
        resource.set("LegalCopyright", "Автор программы: MChuvilevM");
        resource.set("OriginalFilename", "intechline-launcher.exe");
        resource.set("InternalName", "intechline-launcher");
        resource.compile().expect("cannot embed Intechline application icon");
    }
}
