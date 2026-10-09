//! 字体加载工具
//!
//! 字体字节统一经 [`crate::asset::AssetProvider`] 获取：桌面走默认的
//! `FsAssetProvider`（读盘，行为与改造前一致），Web/Android 通过注入
//! `EmbeddedAssetProvider` 改为读内嵌资源，本函数无需改动。

/// 加载微软雅黑/黑体字体（自动搜索多个可能的路径）
///
/// 按优先级依次尝试以下候选路径，取第一个能成功加载的：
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
    let provider = crate::asset::global_provider();
    // 候选字体文件路径列表，按优先级排序
    let possible_paths = [
        "assets/simhei_subset.ttf",
        "assets/simhei.ttf",
        "C:/Windows/Fonts/simhei.ttf",
        "assets/fonts/msyh.ttc",
        "C:/Windows/Fonts/msyh.ttc",
    ];

    for path in possible_paths.iter() {
        if let Ok(data) = provider.load(path) {
            return Ok(data);
        }
    }

    Err("Could not find font file (simhei_subset.ttf, simhei.ttf or msyh.ttc)".to_string())
}
