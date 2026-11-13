//! 字体加载工具
//!
//! 字体字节统一经 [`crate::asset::AssetProvider`] 获取：桌面走默认的
//! `FsAssetProvider`（读盘，行为与改造前一致），Web/Android 通过注入
//! `EmbeddedAssetProvider` 改为读内嵌资源，本函数无需改动。

/// 字体候选路径（按优先级）。
///
/// Web 入口（`huiyu-gui-platform-web::web_asset`）在装配宿主页预取表后，用**同一份**
/// 清单做「字体是否随产物分发」的预检（清单为空/候选全 miss 时先于 shaping panic
/// 打出可读诊断，见路线图 M12·W3）。两处必须同源，故集中在此声明。
pub const FONT_CANDIDATE_PATHS: [&str; 5] = [
    "assets/simhei_subset.ttf",
    "assets/simhei.ttf",
    "C:/Windows/Fonts/simhei.ttf",
    "assets/fonts/msyh.ttc",
    "C:/Windows/Fonts/msyh.ttc",
];

/// Android 系统 CJK 字体路径（按优先级）。
///
/// 为什么必须在这里兜底：fontdb 的 `load_system_fonts` 不覆盖 Android，
/// `FontSystem::new()` 在 Android 上只解析到 **0 个字体**；而上面那套候选
/// （`assets/` 内嵌 + `C:/Windows/Fonts`）在 Android 上同样全 miss。
/// 一旦字库为空，shaping 里的 `FontFallbackIter` 拿不到任何 face，cosmic-text 会
/// `expect("no default font found")` panic（渲染线程崩溃 → Activity 被销毁，
/// 表现为「点开即闪退」）。
///
/// 注意这里**不走 AssetProvider**：Web/Android 注入的 `EmbeddedAssetProvider` 只认
/// 编译期内嵌表，读不到系统目录，故由 [`load_msyh_font`] 直接 `std::fs` 读盘。
/// 系统 CJK 字体在 AOSP 7+ 与各家 ROM 上均存在（TTC 取集合内首个字面即可）。
pub const ANDROID_SYSTEM_FONT_PATHS: [&str; 4] = [
    "/system/fonts/NotoSansCJK-Regular.ttc",
    "/system/fonts/NotoSansSC-Regular.otf",
    "/system/fonts/DroidSansFallback.ttf",
    "/system/fonts/DroidSansFallbackLegacy.ttf",
];

/// iOS 系统 CJK 字体路径（按优先级）。
///
/// 与 [`ANDROID_SYSTEM_FONT_PATHS`] 同源、目的相同，但 iOS 的情形略不一样：
/// fontdb 0.16 的 `load_system_fonts` 走的是**桌面路径扫描**（macOS `/System/Library/Fonts`
/// 等，按 `target_os = "macos"` 分支），iOS（`target_os = "ios"`）走不到那条分支，
/// `FontSystem::new()` 在 iOS 上多半同样解析不到 CJK 字面；而 [`FONT_CANDIDATE_PATHS`]
/// （`assets/` 内嵌 + `C:/Windows/Fonts`）在 iOS 上也全 miss。字库一旦为空，shaping 里的
/// `FontFallbackIter` 拿不到任何 face，cosmic-text 会 `expect("no default font found")` panic。
///
/// 这里同样**不走 AssetProvider**（`EmbeddedAssetProvider` 只认编译期内嵌表），由
/// [`load_msyh_font`] 直接 `std::fs` 读盘。iOS 沙箱一般允许只读 `/System/Library/Fonts` 下的
/// 系统字体（PingFang 为现代 iOS 的主 CJK 字体集合，含 SC/TC/HK 多字面，取首个即可）；
/// 个别系统版本收紧权限时会全部 miss——此时返回 [`Err`]，交调用方 `FontSystem::new()`
/// （fontdb 默认加载）已尽力加载的内容兜底，本分支只增不减、与 Android 口径一致。
pub const IOS_SYSTEM_FONT_PATHS: [&str; 4] = [
    "/System/Library/Fonts/PingFang.ttc",
    "/System/Library/Fonts/STHeiti Light.ttc",
    "/System/Library/Fonts/STHeiti Medium.ttc",
    "/System/Library/Fonts/Heiti.ttc",
];

/// 解析 CSS 风格的 `font-family` **逗号回退链**（M35·P1）。
///
/// 把 `"PingFang SC, \"Noto Sans CJK SC\", sans-serif"` 这样的声明切成**保序**的候选族名序列：
/// 按 `,` 切分 → 逐项 `trim` → 剥成对包裹的双/单引号 → 再去空白 → 丢弃空项。
/// `sans-serif` / `serif` / `monospace` 这类 generic 关键字**原样透传**，交各渲染后端自行决定
/// 如何映射到库里真实族名（本函数只做纯字符串切分、零依赖、可无头单测）。
///
/// 渲染后端（tiny-skia / vello-cpu）据此沿链取第一个「库里实际存在」的族；全链皆缺再落
/// 系统替身族。缺失字形的逐 codepoint 回退（emoji / 图标字体按 run 切段）由 cosmic-text 的
/// `FontFallbackIter` 自动完成——前提是选定族后**不**用 `Family::Owned` 覆盖整段，故本函数
/// 只产出候选名、不产出 `Family`。
pub fn family_chain(requested: &str) -> Vec<&str> {
    requested
        .split(',')
        .map(|seg| seg.trim())
        .map(|seg| seg.trim_matches(|c| c == '"' || c == '\''))
        .map(|seg| seg.trim())
        .filter(|seg| !seg.is_empty())
        .collect()
}

/// 加载微软雅黑/黑体字体（自动搜索多个可能的路径）
///
/// 按 [`FONT_CANDIDATE_PATHS`] 的优先级依次尝试，取第一个能成功加载的：
/// 1. 项目资源目录下的 simhei_subset.ttf（精简黑体）
/// 2. 项目资源目录下的 simhei.ttf（完整黑体）
/// 3. Windows 系统字体目录下的 simhei.ttf
/// 4. 项目资源目录下的 msyh.ttc（微软雅黑字体集合）
/// 5. Windows 系统字体目录下的 msyh.ttc
/// 6. Android：系统 CJK 字体（见 [`ANDROID_SYSTEM_FONT_PATHS`]，直读 `/system/fonts`）
/// 7. iOS：系统 CJK 字体（见 [`IOS_SYSTEM_FONT_PATHS`]，直读 `/System/Library/Fonts`）
///
/// # 返回值
/// - 找到字体时返回字体数据的字节数组
/// - 所有路径均未找到时返回错误信息字符串（含全部候选路径，便于定位部署漏拷）
pub fn load_msyh_font() -> Result<Vec<u8>, String> {
    let provider = crate::asset::global_provider();

    for path in FONT_CANDIDATE_PATHS.iter() {
        if let Ok(data) = provider.load(path) {
            return Ok(data);
        }
    }

    // Android 兜底：直读系统字体（内嵌提供者只认编译期内嵌表，读不到 /system/fonts）。
    // 不补这一步，Android 上字库为空 → cosmic-text shaping panic → 应用启动即退出。
    #[cfg(target_os = "android")]
    {
        for path in ANDROID_SYSTEM_FONT_PATHS.iter() {
            if let Ok(data) = std::fs::read(path) {
                return Ok(data);
            }
        }
    }

    // iOS 兜底：直读系统字体（与 Android 对称；内嵌提供者读不到 /System/Library/Fonts）。
    // 全 miss 时返回 Err，由调用方 FontSystem::new() 的 fontdb 默认加载继续兜底。
    #[cfg(target_os = "ios")]
    {
        for path in IOS_SYSTEM_FONT_PATHS.iter() {
            if let Ok(data) = std::fs::read(path) {
                return Ok(data);
            }
        }
    }
    Err(format!(
        "Could not find font file; tried {:?}",
        FONT_CANDIDATE_PATHS
    ))
}

#[cfg(test)]
mod tests {
    use super::family_chain;

    /// 单族：原样一个候选。
    #[test]
    fn family_chain_single() {
        assert_eq!(family_chain("Microsoft YaHei"), vec!["Microsoft YaHei"]);
    }

    /// 多逗号回退链：保序、逐项 trim。
    #[test]
    fn family_chain_multiple_comma_preserves_order() {
        assert_eq!(
            family_chain("PingFang SC, Noto Sans CJK SC, sans-serif"),
            vec!["PingFang SC", "Noto Sans CJK SC", "sans-serif"]
        );
    }

    /// 含空白 / 尾随逗号 / 空段：去空、不 panic。
    #[test]
    fn family_chain_trims_and_drops_empty() {
        assert_eq!(family_chain("  SimSun , , Heiti ,"), vec!["SimSun", "Heiti"]);
        assert!(family_chain("").is_empty());
        assert!(family_chain("   ").is_empty());
    }

    /// generic 关键字原样透传；成对包裹引号被剥离。
    #[test]
    fn family_chain_generic_and_quotes() {
        assert_eq!(family_chain("\"Noto Sans\", monospace"), vec!["Noto Sans", "monospace"]);
        assert_eq!(family_chain("'SimHei'"), vec!["SimHei"]);
    }
}
