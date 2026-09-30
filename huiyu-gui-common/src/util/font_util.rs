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

/// 加载微软雅黑/黑体字体（自动搜索多个可能的路径）
///
/// 按优先级依次尝试以下路径查找字体文件：
/// 1. 项目资源目录下的 simhei_subset.ttf（精简黑体）
/// 2. 项目资源目录下的 simhei.ttf（完整黑体）
/// 3. Windows 系统字体目录下的 simhei.ttf
/// 4. 项目资源目录下的 msyh.ttc（微软雅黑字体集合）
/// 5. Windows 系统字体目录下的 msyh.ttc
///
/// # 返回值
/// - 找到字体时返回字体数据的字节数组
/// - 所有路径均未找到时返回错误信息字符串
pub fn load_msyh_font() -> Result<Vec<u8>, String> {
    // 候选字体文件路径列表，按优先级排序
    let possible_paths = [
        "assets/simhei_subset.ttf",
        "assets/simhei.ttf",
        "C:/Windows/Fonts/simhei.ttf",
        "assets/fonts/msyh.ttc",
        "C:/Windows/Fonts/msyh.ttc",
    ];

    for path in possible_paths.iter() {
        if Path::new(path).exists() {
            return load_font_from_path(path);
        }
    }

    Err("Could not find font file (simhei_subset.ttf, simhei.ttf or msyh.ttc)".to_string())
}
