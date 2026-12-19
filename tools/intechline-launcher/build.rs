use std::{env, fs::File, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=../../assets/intechline-logo.png");

    #[cfg(target_os = "windows")]
    {
        let source = include_bytes!("../../assets/intechline-logo.png");
        let decoded = image::load_from_memory(source).expect("cannot decode Intechline logo");
        let rgba = decoded.to_rgba8();
        let (width, height) = rgba.dimensions();

        let icon_image = ico::IconImage::from_rgba_data(width, height, rgba.into_raw());
        let mut icon_dir = ico::IconDir::new(ico::ResourceType::Icon);
        let entry = ico::IconDirEntry::encode(&icon_image).expect("cannot encode Intechline ICO");
        icon_dir.add_entry(entry);

        let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR is missing"));
        let icon_path = out_dir.join("intechline.ico");
        let mut icon_file = File::create(&icon_path).expect("cannot create icon file");
        icon_dir.write(&mut icon_file).expect("cannot write icon file");

        let mut resource = winres::WindowsResource::new();
        resource.set_icon(icon_path.to_str().expect("invalid icon path"));
        resource.set("FileDescription", "Интехлайн — запуск сайта");
        resource.set("ProductName", "Интехлайн");
        resource.set("CompanyName", "Интехлайн");
        resource.compile().expect("cannot embed Intechline application icon");
    }
}
