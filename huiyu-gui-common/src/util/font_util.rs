use std::fs::File;
use std::io::Read;
use std::path::Path;

pub fn load_font_from_path<P: AsRef<Path>>(path: P) -> Result<Vec<u8>, String> {
    let path_ref = path.as_ref();
    let mut file = File::open(path_ref)
        .map_err(|e| format!("Failed to open font file: {}", e))?;
    let mut buffer = Vec::new();
    file.read_to_end(&mut buffer)
        .map_err(|e| format!("Failed to read font file: {}", e))?;
    Ok(buffer)
}

pub fn load_msyh_font() -> Result<Vec<u8>, String> {
    let possible_paths = [
        "assets/simhei_subset.ttf",
        "assets/simhei.ttf",
        "C:/Windows/Fonts/simhei.ttf",
        "assets/msyh.ttc",
        "C:/Windows/Fonts/msyh.ttc",
    ];

    for path in possible_paths.iter() {
        if Path::new(path).exists() {
            return load_font_from_path(path);
        }
    }

    Err("Could not find font file (simhei_subset.ttf, simhei.ttf or msyh.ttc)".to_string())
}
