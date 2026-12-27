//! 字体加载工具
//!
//! 字体字节统一经 [`crate::asset::AssetProvider`] 获取：桌面走默认的
//! `FsAssetProvider`（读盘，行为与改造前一致），Web/Android 通过注入
//! `EmbeddedAssetProvider` 改为读内嵌资源，本函数无需改动。
//! 字体资产支持压缩存储（`.br` / `.gz`，或逻辑路径自动回退到压缩变体）：
//! 加载时识别并按需解压，解压结果按进程级缓存复用（见「压缩字体」节）。

use std::sync::{OnceLock, RwLock};

/// 字体候选路径（按优先级）。
///
/// Web 入口（`huiyu-gui-platform-web::web_asset`）在装配宿主页预取表后，用**同一份**
/// 清单做「字体是否随产物分发」的预检（清单为空/候选全 miss 时先于 shaping panic
/// 打出可读诊断）。两处必须同源，故集中在此声明。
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

// ==================== P2-9 字体回退（符号 / 图标 / 彩色 emoji） ====================

/// 回退字体候选（P2-9）：族名 → 若干系统/内嵌字体文件路径。
///
/// 目的：cosmic-text 缺字形时按「回退族清单」逐族找覆盖该脚本的字面。CJK/拉丁主字体
/// 之后依次追加**彩色 emoji 字体**（CBDT/COLR 位图字形，须排在符号族之前以免被单色
/// 轮廓抢先命中）与**符号 / 图标字体**（单色图标字形可直出），使符号、图标字体与 emoji
/// 都能渲染而不缺字/吐豆腐块。
///
/// 各平台可用字体（清单按平台裁剪，路径按「先内嵌再系统」尝试）：
/// - Windows：`Segoe UI Symbol`、`Segoe Fluent Icons`、`Segoe MDL2 Assets`、`Segoe UI Emoji`
///   （文件 `seguiemj.ttf` / `seguisym.ttf` / `SegoeIcons.ttf` / `segmdl2.ttf`）；
/// - macOS：`Apple Symbols`、`Apple Color Emoji`、`SF Pro Text`；
/// - iOS：`Apple Symbols`、`Apple Color Emoji`、`Helvetica`（路径含 `/System/Library/Fonts/Core`）；
/// - Linux：`Noto Sans Symbols` / `Noto Sans Symbols 2`、`Noto Color Emoji`、`DejaVu Sans`；
/// - Android：`Noto Sans Symbols` / `Noto Sans Symbols 2`、`Noto Color Emoji`（`/system/fonts`）；
/// - 其余（Web/wasm 等）：内嵌 `assets/fonts/` 下的符号/emoji 字体 + 通用跨平台族名。
///
/// 库内已存在同族字面时调用方可跳过加载（见渲染后端），避免重复占内存。
#[derive(Debug, Clone, Copy)]
pub struct FallbackFontSpec {
    /// 字体的族名（与字体内部 name 表一致，供「是否已加载」判断）。
    pub family: &'static str,
    /// 候选文件路径（按优先级，先内嵌资源后系统绝对路径）。
    pub paths: &'static [&'static str],
}

/// 平台回退字体族清单（CJK → 彩色 emoji → 符号/图标 的顺序）。
///
/// 供 cosmic-text 自定义 `Fallback` 的 `common_fallback` 使用：在主选字体缺字形时
/// 先按本清单挑族，再退到库内其余字面。跨平台各有一份，顺序与文档一致。
///
/// 注意 emoji 族必须排在符号/图标族**之前**：`Segoe UI Symbol` 等符号字体同样收录了
/// emoji 码点（单色轮廓字形），若排在前会抢先命中导致 emoji 被画成单色；反之 emoji
/// 字体不覆盖 PUA 图标码点（如 U+E706），图标仍能落到符号/图标字体上。
#[cfg(target_os = "windows")]
pub fn fallback_font_families() -> &'static [&'static str] {
    &[
        // CJK 兜底（拉丁/汉字缺字时）
        "Microsoft YaHei",
        "Microsoft YaHei UI",
        "SimSun",
        "SimHei",
        // 彩色 emoji（CBDT/COLR，优先于符号族的单色 emoji 字形）
        "Segoe UI Emoji",
        // 符号 / 图标字体（单色字形可直出；PUA 图标码点）
        "Segoe UI Symbol",
        "Segoe Fluent Icons",
        "Segoe MDL2 Assets",
        "Segoe UI Historic",
    ]
}

#[cfg(target_os = "macos")]
pub fn fallback_font_families() -> &'static [&'static str] {
    &[
        "PingFang SC",
        "Hiragino Sans GB",
        "STHeiti",
        "Apple Color Emoji",
        "Apple Symbols",
        "SF Pro Text",
    ]
}

#[cfg(target_os = "ios")]
pub fn fallback_font_families() -> &'static [&'static str] {
    &[
        "PingFang SC",
        "STHeiti",
        "Heiti SC",
        "Apple Color Emoji",
        "Apple Symbols",
        "SF Pro Text",
        "Helvetica",
    ]
}

#[cfg(target_os = "android")]
pub fn fallback_font_families() -> &'static [&'static str] {
    &[
        "Noto Sans CJK SC",
        "Noto Sans SC",
        "Droid Sans Fallback",
        "Noto Color Emoji",
        "Noto Sans Symbols",
        "Noto Sans Symbols 2",
    ]
}

#[cfg(all(unix, not(any(target_os = "macos", target_os = "ios", target_os = "android"))))]
pub fn fallback_font_families() -> &'static [&'static str] {
    &[
        "Noto Sans CJK SC",
        "Noto Sans SC",
        "Source Han Sans SC",
        "Noto Color Emoji",
        "Noto Sans Symbols",
        "Noto Sans Symbols 2",
        "DejaVu Sans",
    ]
}

#[cfg(all(
    not(target_os = "windows"),
    not(target_os = "macos"),
    not(target_os = "ios"),
    not(target_os = "android"),
    not(unix)
))]
pub fn fallback_font_families() -> &'static [&'static str] {
    &[
        "Microsoft YaHei",
        "Noto Sans CJK SC",
        "Noto Sans SC",
        "PingFang SC",
        "Segoe UI Emoji",
        "Apple Color Emoji",
        "Noto Color Emoji",
        "Segoe UI Symbol",
        "Apple Symbols",
        "Noto Sans Symbols",
        "Noto Sans Symbols 2",
        "DejaVu Sans",
    ]
}

#[cfg(target_os = "windows")]
pub fn fallback_font_specs() -> &'static [FallbackFontSpec] {
    &[
        FallbackFontSpec {
            family: "Segoe UI Symbol",
            paths: &["C:/Windows/Fonts/seguisym.ttf"],
        },
        FallbackFontSpec {
            family: "Segoe Fluent Icons",
            paths: &["C:/Windows/Fonts/SegoeIcons.ttf"],
        },
        FallbackFontSpec {
            family: "Segoe MDL2 Assets",
            paths: &["C:/Windows/Fonts/segmdl2.ttf"],
        },
        FallbackFontSpec {
            family: "Segoe UI Emoji",
            paths: &["assets/fonts/seguiemj.ttf", "C:/Windows/Fonts/seguiemj.ttf"],
        },
    ]
}

#[cfg(target_os = "macos")]
pub fn fallback_font_specs() -> &'static [FallbackFontSpec] {
    &[
        FallbackFontSpec {
            family: "Apple Symbols",
            paths: &["/System/Library/Fonts/Apple Symbols.ttf"],
        },
        FallbackFontSpec {
            family: "Apple Color Emoji",
            paths: &["assets/fonts/AppleColorEmoji.ttc", "/System/Library/Fonts/Apple Color Emoji.ttc"],
        },
    ]
}

#[cfg(target_os = "ios")]
pub fn fallback_font_specs() -> &'static [FallbackFontSpec] {
    &[
        FallbackFontSpec {
            family: "Apple Symbols",
            paths: &[
                "/System/Library/Fonts/Apple Symbols.ttf",
                "/System/Library/Fonts/Core/AppleSymbols.ttf",
            ],
        },
        FallbackFontSpec {
            family: "Apple Color Emoji",
            paths: &[
                "assets/fonts/AppleColorEmoji.ttc",
                "/System/Library/Fonts/Apple Color Emoji.ttc",
                "/System/Library/Fonts/Core/AppleColorEmoji-160px.ttf",
            ],
        },
    ]
}

#[cfg(target_os = "android")]
pub fn fallback_font_specs() -> &'static [FallbackFontSpec] {
    &[
        FallbackFontSpec {
            family: "Noto Sans Symbols",
            paths: &[
                "/system/fonts/NotoSansSymbols-Regular.ttf",
                "/system/fonts/NotoSansSymbols-Regular-Subsetted.ttf",
            ],
        },
        FallbackFontSpec {
            family: "Noto Sans Symbols 2",
            paths: &["/system/fonts/NotoSansSymbols2-Regular.ttf"],
        },
        FallbackFontSpec {
            family: "Noto Color Emoji",
            paths: &["assets/fonts/NotoColorEmoji.ttf", "/system/fonts/NotoColorEmoji.ttf"],
        },
    ]
}

#[cfg(all(unix, not(any(target_os = "macos", target_os = "ios", target_os = "android"))))]
pub fn fallback_font_specs() -> &'static [FallbackFontSpec] {
    &[
        FallbackFontSpec {
            family: "Noto Sans Symbols",
            paths: &[
                "assets/fonts/NotoSansSymbols-Regular.ttf",
                "/usr/share/fonts/truetype/noto/NotoSansSymbols-Regular.ttf",
                "/usr/share/fonts/noto/NotoSansSymbols-Regular.ttf",
            ],
        },
        FallbackFontSpec {
            family: "Noto Sans Symbols 2",
            paths: &[
                "/usr/share/fonts/truetype/noto/NotoSansSymbols2-Regular.ttf",
                "/usr/share/fonts/noto/NotoSansSymbols2-Regular.ttf",
            ],
        },
        FallbackFontSpec {
            family: "Noto Color Emoji",
            paths: &[
                "assets/fonts/NotoColorEmoji.ttf",
                "/usr/share/fonts/truetype/noto/NotoColorEmoji.ttf",
                "/usr/share/fonts/noto-emoji/NotoColorEmoji.ttf",
                "/usr/share/fonts/google-noto-emoji/NotoColorEmoji.ttf",
            ],
        },
        FallbackFontSpec {
            family: "DejaVu Sans",
            paths: &[
                "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
                "/usr/share/fonts/dejavu/DejaVuSans.ttf",
            ],
        },
    ]
}

#[cfg(all(
    not(target_os = "windows"),
    not(target_os = "macos"),
    not(target_os = "ios"),
    not(target_os = "android"),
    not(unix)
))]
pub fn fallback_font_specs() -> &'static [FallbackFontSpec] {
    &[
        FallbackFontSpec {
            family: "Noto Sans Symbols",
            paths: &[
                "assets/fonts/NotoSansSymbols-Regular.ttf",
                "/usr/share/fonts/truetype/noto/NotoSansSymbols-Regular.ttf",
            ],
        },
        FallbackFontSpec {
            family: "Noto Sans Symbols 2",
            paths: &["assets/fonts/NotoSansSymbols2-Regular.ttf"],
        },
        FallbackFontSpec {
            family: "Noto Color Emoji",
            paths: &[
                "assets/fonts/NotoColorEmoji.ttf",
                "/usr/share/fonts/truetype/noto/NotoColorEmoji.ttf",
            ],
        },
    ]
}

/// 读取全部可用的回退字体数据（P2-9）：逐 [`FallbackFontSpec`] 依次尝试 `paths`，每个族取首个
/// 成功读到的文件，返回 `(族名, 字体字节)` 列表。
///
/// 路径逐条经 [`font_storage_variants`] 展开（原路径 → `.br` → `.gz`）并由
/// `read_stored_font_candidate` 读取（先 [`crate::asset::global_provider`]，再 `std::fs::read`
/// 直读系统绝对路径；Web 的嵌入式 provider 读不到系统目录，直读在 wasm 上返回 Err 优雅跳过），
/// 压缩字体在读取后自动解压。全部 miss 时返回空表；调用方据此静默降级（无回退字体时退到库内其余字面）。
pub fn load_fallback_font_data() -> Vec<(String, Vec<u8>)> {
    let mut out: Vec<(String, Vec<u8>)> = Vec::new();
    for spec in fallback_font_specs() {
        'spec: for path in spec.paths {
            for candidate in font_storage_variants(path) {
                if let Ok(Some(data)) = read_stored_font_candidate(&candidate) {
                    out.push((spec.family.to_string(), data));
                    break 'spec;
                }
            }
        }
    }
    out
}

// ==================== 压缩字体（存储压缩、加载时解压） ====================

/// 压缩字体支持的存储后缀（按探测优先级：原文件 → `.br` → `.gz`）。
pub const COMPRESSED_FONT_SUFFIXES: [&str; 2] = [".br", ".gz"];

/// 解压后字体字节上限（防损坏/恶意压缩数据「解压炸弹」占满内存；正常 CJK 字体远小于此值）。
const MAX_DECOMPRESSED_FONT_BYTES: usize = 256 * 1024 * 1024;

/// 解压缓存总预算（字节）：只缓存压缩字体的解压结果，避免多窗口/重建渲染器重复解压。
const DECOMPRESSED_FONT_CACHE_BUDGET: usize = 64 * 1024 * 1024;

/// 展开字体逻辑路径为可能的存储候选（保序）。
///
/// 字体资产可按原始文件、`.br`（brotli）或 `.gz`（gzip）任一形式存放：
/// 传入逻辑路径（如 `assets/fonts/msyh.ttc`）时依次返回原路径、`<path>.br`、`<path>.gz`；
/// 传入的路径本身已带压缩后缀则只返回它自己（避免叠加成 `.gz.gz`）。该顺序即加载优先级，
/// 同时被 Web 资源预检（[`font_storage_matches`]）复用，两处必须同源。
pub fn font_storage_variants(path: &str) -> Vec<String> {
    let lower = path.to_ascii_lowercase();
    if COMPRESSED_FONT_SUFFIXES.iter().any(|suffix| lower.ends_with(suffix)) {
        return vec![path.to_string()];
    }
    let mut out = Vec::with_capacity(1 + COMPRESSED_FONT_SUFFIXES.len());
    out.push(path.to_string());
    for suffix in COMPRESSED_FONT_SUFFIXES {
        out.push(format!("{path}{suffix}"));
    }
    out
}

/// `stored` 是否可作为逻辑字体路径 `candidate` 的存储形式（本身或压缩变体）。
pub fn font_storage_matches(candidate: &str, stored: &str) -> bool {
    font_storage_variants(candidate).iter().any(|v| v == stored)
}

/// 存储字节的压缩类型（魔数优先、后缀兜底；`.br` 无固定魔数只能靠后缀）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FontCompression {
    None,
    Gzip,
    Brotli,
}

fn detect_font_compression(path: &str, data: &[u8]) -> FontCompression {
    if data.starts_with(&[0x1f, 0x8b]) {
        return FontCompression::Gzip;
    }
    let lower = path.to_ascii_lowercase();
    if lower.ends_with(".gz") {
        FontCompression::Gzip
    } else if lower.ends_with(".br") {
        FontCompression::Brotli
    } else {
        FontCompression::None
    }
}

/// 解压缓存键：（存储路径、压缩字节长度、压缩字节 hash）。
type DecompressedFontKey = (String, usize, u64);

/// 进程级解压缓存条目：缓存键 + 解压后的字节。
type DecompressedFontEntry = (DecompressedFontKey, Vec<u8>);

/// 进程级解压缓存（按插入顺序淘汰最旧条目，总预算 [`DECOMPRESSED_FONT_CACHE_BUDGET`]）。
static DECOMPRESSED_FONT_CACHE: OnceLock<RwLock<Vec<DecompressedFontEntry>>> = OnceLock::new();

fn decompressed_font_cache() -> &'static RwLock<Vec<DecompressedFontEntry>> {
    DECOMPRESSED_FONT_CACHE.get_or_init(|| RwLock::new(Vec::new()))
}

fn decompressed_cache_key(path: &str, data: &[u8]) -> DecompressedFontKey {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let mut hasher = DefaultHasher::new();
    data.hash(&mut hasher);
    (path.to_string(), data.len(), hasher.finish())
}

/// 清空压缩字体解压缓存（内存吃紧或测试时可用；后续加载会按需重新解压）。
pub fn clear_font_decompress_cache() {
    decompressed_font_cache()
        .write()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clear();
}

/// 解压并限制输出体积（`take(上限 + 1)` 读满即判定超限，防解压炸弹）。
fn read_capped_font<R: std::io::Read>(reader: R, path: &str) -> Result<Vec<u8>, String> {
    use std::io::Read;
    let mut out = Vec::new();
    let mut limited = reader.take(MAX_DECOMPRESSED_FONT_BYTES as u64 + 1);
    limited
        .read_to_end(&mut out)
        .map_err(|e| format!("字体解压失败 {path}: {e}"))?;
    if out.len() > MAX_DECOMPRESSED_FONT_BYTES {
        return Err(format!(
            "字体解压结果超过上限 {MAX_DECOMPRESSED_FONT_BYTES} 字节: {path}"
        ));
    }
    if out.is_empty() {
        return Err(format!("字体解压结果为空: {path}"));
    }
    Ok(out)
}

/// 按需解压字体字节：未压缩原样返回；gzip/brotli 解压并走进程级缓存。
fn decode_font_bytes(path: &str, data: Vec<u8>) -> Result<Vec<u8>, String> {
    let kind = detect_font_compression(path, &data);
    if kind == FontCompression::None {
        return Ok(data);
    }
    let key = decompressed_cache_key(path, &data);
    {
        let cache = decompressed_font_cache()
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some((_, cached)) = cache.iter().find(|(k, _)| *k == key) {
            return Ok(cached.clone());
        }
    }
    let decoded = match kind {
        FontCompression::Gzip => {
            let mut decoder = flate2::read::GzDecoder::new(data.as_slice());
            read_capped_font(&mut decoder, path)?
        }
        FontCompression::Brotli => {
            let mut decoder = brotli_decompressor::Decompressor::new(data.as_slice(), 8192);
            read_capped_font(&mut decoder, path)?
        }
        FontCompression::None => return Ok(data),
    };
    // 写入缓存：超过总预算时淘汰最旧条目；单项超预算不缓存（不改变正确性）。
    if decoded.len() <= DECOMPRESSED_FONT_CACHE_BUDGET {
        let mut cache = decompressed_font_cache()
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if !cache.iter().any(|(k, _)| *k == key) {
            let mut total: usize = cache.iter().map(|(_, b)| b.len()).sum();
            while total + decoded.len() > DECOMPRESSED_FONT_CACHE_BUDGET && !cache.is_empty() {
                total -= cache.remove(0).1.len();
            }
            cache.push((key, decoded.clone()));
        }
    }
    Ok(decoded)
}

/// 读取单个存储候选（原路径或压缩变体）并按需解压：
/// - `Ok(Some(..))`：命中且（若压缩）解压成功；
/// - `Ok(None)`：该候选不存在/为空（调用方继续尝试下一候选）；
/// - `Err(..)`：候选存在但解压失败（含路径与原因，便于定位坏字体包）。
fn read_stored_font_candidate(path: &str) -> Result<Option<Vec<u8>>, String> {
    let provider = crate::asset::global_provider();
    if let Ok(data) = provider.load(path)
        && !data.is_empty() {
            return decode_font_bytes(path, data).map(Some);
        }
    if let Ok(data) = std::fs::read(path)
        && !data.is_empty() {
            return decode_font_bytes(path, data).map(Some);
        }
    Ok(None)
}

// ==================== 自定义字体注册（相对路径 + 别名） ====================

/// 一条已注册的自定义字体：`name` 是供 `font-family` 引用的注册名，`path` 是字体文件路径
/// （可为相对路径或内嵌资源键）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegisteredFont {
    /// 注册名（`font-family` / 主题 `font_family` 中书写）。
    pub name: String,
    /// 字体文件路径（原样保存，加载时经全局资源提供者解析）。
    pub path: String,
}

/// 进程级自定义字体注册表（按注册顺序保存；同名忽略 ASCII 大小写覆盖）。
fn registered_fonts_lock() -> &'static RwLock<Vec<RegisteredFont>> {
    static REGISTRY: OnceLock<RwLock<Vec<RegisteredFont>>> = OnceLock::new();
    REGISTRY.get_or_init(|| RwLock::new(Vec::new()))
}

/// 读取字体文件字节并返回解压后的字体数据：先经 [`crate::asset::global_provider`]（相对路径按
/// [`crate::asset::FsAssetProvider`] 的工作目录 / 可执行文件目录 / 工作区 crate 资源根规则
/// 解析，Web/Android 读内嵌资源），再回退 `std::fs::read`（Android/iOS 系统绝对路径内嵌
/// 提供者读不到，且 wasm 上返回 Err 优雅跳过）。
///
/// 路径经 [`font_storage_variants`] 展开：写逻辑路径即可读到同名的 `.br` / `.gz` 压缩字体，
/// 读取后自动解压（见 [`decode_font_bytes`]）；压缩数据损坏时返回解压错误而非静默 miss。
fn read_font_file(path: &str) -> Result<Vec<u8>, String> {
    for candidate in font_storage_variants(path) {
        if let Some(data) = read_stored_font_candidate(&candidate)? {
            return Ok(data);
        }
    }
    Err(format!("font file not found or empty: {path}"))
}

/// 注册一个自定义字体：`path` 可为相对路径（解析规则见 [`crate::asset::FsAssetProvider`]，
/// Web/Android 为内嵌资源键），`name` 注册后可直接写入 `font-family`（支持逗号回退链，
/// 如 `"MyFont, Microsoft YaHei"`）。
///
/// 注册时即时校验路径可读且非空；同名（忽略 ASCII 大小写）重复注册覆盖原路径。
/// 字体在渲染器创建时装入字体库（见渲染后端 `new`），故应在创建窗口前注册。
pub fn register_font(name: &str, path: &str) -> Result<(), String> {
    let name = name.trim();
    let path = path.trim();
    if name.is_empty() {
        return Err("font name must not be empty".to_string());
    }
    if path.is_empty() {
        return Err("font path must not be empty".to_string());
    }
    // 立即验证路径可解析且能读到非空字体字节，避免配置错误拖到建窗时才暴露。
    read_font_file(path)?;

    let mut list = registered_fonts_lock()
        .write()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(existing) = list
        .iter_mut()
        .find(|entry| entry.name.eq_ignore_ascii_case(name))
    {
        existing.name = name.to_string();
        existing.path = path.to_string();
    } else {
        list.push(RegisteredFont {
            name: name.to_string(),
            path: path.to_string(),
        });
    }
    Ok(())
}

/// 注销已注册的自定义字体（忽略 ASCII 大小写）；存在并移除返回 `true`。
pub fn unregister_font(name: &str) -> bool {
    let name = name.trim();
    let mut list = registered_fonts_lock()
        .write()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let before = list.len();
    list.retain(|entry| !entry.name.eq_ignore_ascii_case(name));
    list.len() != before
}

/// 当前已注册的自定义字体快照（按注册顺序）。
pub fn registered_fonts() -> Vec<RegisteredFont> {
    registered_fonts_lock()
        .read()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone()
}

/// 加载全部已注册字体：按注册顺序返回 `(注册名, 路径, 字体字节)`；读取失败的条目跳过
/// （注册时已校验过，此处的跳过只覆盖注册后文件被删除/移动的情况）。
pub fn load_registered_font_data() -> Vec<(String, String, Vec<u8>)> {
    let mut out = Vec::new();
    for entry in registered_fonts() {
        if let Ok(data) = read_font_file(&entry.path) {
            out.push((entry.name, entry.path, data));
        }
    }
    out
}

/// 解析 CSS 风格的 `font-family` **逗号回退链**。
///
/// 把 `"PingFang SC, \"Noto Sans CJK SC\", sans-serif"` 这样的声明切成**保序**的候选族名序列：
/// 按 `,` 切分 → 逐项 `trim` → 剥成对包裹的双/单引号 → 再去空白 → 丢弃空项。
/// `sans-serif` / `serif` / `monospace` 这类 generic 关键字**原样透传**，交各渲染后端自行决定
/// 如何映射到库里真实族名（本函数只做纯字符串切分、零依赖、可无头单测）。
///
/// 渲染后端（tiny-skia / vello-cpu / wgpu）据此沿链取第一个「库里实际存在」的族；全链皆缺再落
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
/// 按 [`FONT_CANDIDATE_PATHS`] 的优先级依次尝试，取第一个能成功加载的（每个候选再按
/// [`font_storage_variants`] 尝试原文件与 `.br` / `.gz` 压缩字体，压缩的一律解压后返回）：
/// 1. 项目资源目录下的 simhei_subset.ttf（精简黑体）
/// 2. 项目资源目录下的 simhei.ttf（完整黑体）
/// 3. Windows 系统字体目录下的 simhei.ttf
/// 4. 项目资源目录下的 msyh.ttc（微软雅黑字体集合）
/// 5. Windows 系统字体目录下的 msyh.ttc
/// 6. Android：系统 CJK 字体（见 [`ANDROID_SYSTEM_FONT_PATHS`]，直读 `/system/fonts`）
/// 7. iOS：系统 CJK 字体（见 [`IOS_SYSTEM_FONT_PATHS`]，直读 `/System/Library/Fonts`）
///
/// # 返回值
/// - 找到字体时返回字体数据的字节数组（已解压）
/// - 所有路径均未找到时返回错误信息字符串（含全部候选路径，便于定位部署漏拷；
///   若命中的压缩字体损坏则附带解压失败原因）
pub fn load_msyh_font() -> Result<Vec<u8>, String> {
    let mut decode_error: Option<String> = None;
    for path in &FONT_CANDIDATE_PATHS {
        for candidate in font_storage_variants(path) {
            match read_stored_font_candidate(&candidate) {
                Ok(Some(data)) => return Ok(data),
                Ok(None) => {}
                Err(err) => decode_error = Some(err),
            }
        }
    }

    // Android 兜底：直读系统字体（内嵌提供者只认编译期内嵌表，读不到 /system/fonts）。
    // 不补这一步，Android 上字库为空 → cosmic-text shaping panic → 应用启动即退出。
    #[cfg(target_os = "android")]
    {
        for path in ANDROID_SYSTEM_FONT_PATHS.iter() {
            if let Ok(data) = std::fs::read(path) {
                if let Ok(bytes) = decode_font_bytes(path, data) {
                    return Ok(bytes);
                }
            }
        }
    }

    // iOS 兜底：直读系统字体（与 Android 对称；内嵌提供者读不到 /System/Library/Fonts）。
    // 全 miss 时返回 Err，由调用方 FontSystem::new() 的 fontdb 默认加载继续兜底。
    #[cfg(target_os = "ios")]
    {
        for path in IOS_SYSTEM_FONT_PATHS.iter() {
            if let Ok(data) = std::fs::read(path) {
                if let Ok(bytes) = decode_font_bytes(path, data) {
                    return Ok(bytes);
                }
            }
        }
    }
    match decode_error {
        Some(err) => Err(format!(
            "Could not find font file; tried {:?} ({err})",
            FONT_CANDIDATE_PATHS
        )),
        None => Err(format!(
            "Could not find font file; tried {:?}",
            FONT_CANDIDATE_PATHS
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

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

    /// P2-9：平台回退族清单含符号/图标字体与彩色 emoji 字体，且无空项/重复项。
    #[test]
    fn fallback_families_cover_symbol_and_emoji() {
        let fams = super::fallback_font_families();
        assert!(fams.len() >= 3, "回退清单至少含 CJK + 符号/图标 + emoji 三类");
        assert!(fams.iter().all(|f| !f.trim().is_empty()), "族名不得为空");
        for (i, a) in fams.iter().enumerate() {
            for b in &fams[i + 1..] {
                assert_ne!(a, b, "回退清单不得有重复族名: {a}");
            }
        }
        let lower: Vec<String> = fams.iter().map(|f| f.to_ascii_lowercase()).collect();
        assert!(
            lower.iter().any(|f| f.contains("emoji")),
            "回退清单必须含彩色 emoji 字体族"
        );
        assert!(
            lower
                .iter()
                .any(|f| f.contains("symbol") || f.contains("icon") || f.contains("mdl2")),
            "回退清单必须含符号/图标字体族"
        );
        // 彩色 emoji 族必须排在符号/图标族之前：符号字体也收录 emoji 码点（单色字形），
        // 排在前会抢走 emoji 导致只出单色轮廓；emoji 字体不覆盖 PUA 图标码点，图标仍由符号族渲染。
        let emoji_pos = fams
            .iter()
            .position(|f| f.to_ascii_lowercase().contains("emoji"))
            .expect("emoji 族");
        let sym_pos = fams
            .iter()
            .position(|f| {
                let l = f.to_ascii_lowercase();
                l.contains("symbol") || l.contains("icon") || l.contains("mdl2")
            })
            .expect("符号族");
        assert!(emoji_pos < sym_pos, "彩色 emoji 族应排在符号/图标族之前");
    }

    /// P2-9：回退字体候选表每项都有非空族名与候选路径；加载函数不 panic、返回数据非空。
    #[test]
    fn fallback_font_specs_well_formed_and_loader_never_panics() {
        let specs = super::fallback_font_specs();
        assert!(!specs.is_empty(), "当前平台应有至少一项回退字体候选");
        for s in specs {
            assert!(!s.family.trim().is_empty(), "候选族名不得为空");
            assert!(!s.paths.is_empty(), "候选 {} 至少给一条路径", s.family);
            assert!(s.paths.iter().all(|p| !p.trim().is_empty()), "候选路径不得为空");
        }
        let loaded = super::load_fallback_font_data();
        for (family, data) in &loaded {
            assert!(!family.trim().is_empty(), "加载结果族名不得为空");
            assert!(!data.is_empty(), "加载结果字体字节不得为空: {family}");
        }
    }

    /// 注册表测试串行锁：避免并行用例互相清空/覆盖全局注册表。
    static REGISTRY_TEST_LOCK: Mutex<()> = Mutex::new(());

    fn clear_registry() {
        registered_fonts_lock()
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clear();
    }

    /// 自定义字体注册表核心流程：相对路径注册 → 可列出 → 加载到字节 → 同名忽略大小写覆盖 → 注销。
    #[test]
    fn registered_font_relative_path_roundtrip() {
        let _guard = REGISTRY_TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        clear_registry();
        // 仓内确实存在的字体资产，走 FsAssetProvider 的相对路径解析（工作区 crate 资源根回退）。
        assert_eq!(register_font("MyCustomFont", "assets/fonts/msyh.ttc"), Ok(()));
        let list = registered_fonts();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].name, "MyCustomFont");
        assert_eq!(list[0].path, "assets/fonts/msyh.ttc");

        let loaded = load_registered_font_data();
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].0, "MyCustomFont");
        assert_eq!(loaded[0].1, "assets/fonts/msyh.ttc");
        assert!(!loaded[0].2.is_empty(), "相对路径应读到非空字体字节");

        // 同名（忽略大小写）覆盖而非新增。
        assert_eq!(register_font("mycustomfont", "assets/fonts/msyh.ttc"), Ok(()));
        assert_eq!(registered_fonts().len(), 1);

        // 注销忽略大小写。
        assert!(unregister_font("MYCUSTOMFONT"));
        assert!(!unregister_font("MyCustomFont"));
        assert!(registered_fonts().is_empty());
        clear_registry();
    }

    /// 非法注册被拒绝且不污染注册表；注册后文件丢失时加载静默跳过（不 panic）。
    #[test]
    fn registered_font_rejects_invalid_and_skips_missing() {
        let _guard = REGISTRY_TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        clear_registry();
        assert!(register_font("", "assets/fonts/msyh.ttc").is_err());
        assert!(register_font("X", "").is_err());
        assert!(register_font("X", "assets/__huiyu_missing_font_12345.ttf").is_err());
        assert!(registered_fonts().is_empty(), "失败注册不得污染注册表");

        // 临时文件（绝对路径）注册成功；删除后重载跳过该条目。
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let file = std::env::temp_dir().join(format!(
            "huiyu_font_reg_{}_{stamp}.ttf",
            std::process::id()
        ));
        std::fs::write(&file, [1u8, 2, 3, 4]).unwrap();
        let path = file.to_string_lossy().into_owned();
        assert!(register_font("TempFont", &path).is_ok());
        let loaded = load_registered_font_data();
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].2, vec![1, 2, 3, 4]);
        let _ = std::fs::remove_file(&file);
        assert!(load_registered_font_data().is_empty(), "文件丢失后加载应跳过该条目");
        assert!(unregister_font("TempFont"));
        clear_registry();
    }

    /// 在系统临时目录下分配一个唯一文件路径，返回（文件路径，字符串形式）。
    fn temp_font_path(tag: &str, file: &str) -> (std::path::PathBuf, String) {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!(
            "huiyu_font_compressed_{tag}_{}_{stamp}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(file);
        let s = path.to_string_lossy().into_owned();
        (path, s)
    }

    fn gzip_bytes(data: &[u8]) -> Vec<u8> {
        use std::io::Write;
        let mut enc = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        enc.write_all(data).unwrap();
        enc.finish().unwrap()
    }

    fn brotli_bytes(data: &[u8]) -> Vec<u8> {
        use std::io::Write;
        let mut enc = brotli::CompressorWriter::new(Vec::new(), 4096, 6, 22);
        enc.write_all(data).unwrap();
        enc.into_inner()
    }

    /// 压缩字体：`.gz` / `.br` 加载时解压；逻辑路径自动回退到压缩变体；坏包返回错误而不 panic。
    #[test]
    fn compressed_font_files_are_decompressed_on_load() {
        let original: Vec<u8> = (0u8..=255).cycle().take(4096).collect();

        // 仅存在 `.ttf.gz`：写逻辑路径 `.ttf` 也能命中并解压；直写压缩路径同样解压。
        let (gz_file, gz_path) = temp_font_path("gz", "demo.ttf.gz");
        let logical = gz_path.trim_end_matches(".gz").to_string();
        std::fs::write(&gz_file, gzip_bytes(&original)).unwrap();
        assert_eq!(read_font_file(&logical).unwrap(), original);
        assert_eq!(read_font_file(&gz_path).unwrap(), original);

        // 再放同名 `.br`：按 font_storage_variants 顺序 `.br` 优先于 `.gz`。
        let br_file = gz_file.with_extension("br"); // demo.ttf.br
        std::fs::write(&br_file, brotli_bytes(&original[..1024])).unwrap();
        assert_eq!(read_font_file(&logical).unwrap(), &original[..1024]);
        // 两种格式各自独立解压正确（直接指定 .gz 仍读 gzip 那份）。
        assert_eq!(read_font_file(&gz_path).unwrap(), original);
        assert_eq!(
            read_font_file(&br_file.to_string_lossy()).unwrap(),
            &original[..1024]
        );

        // 损坏的 gzip 返回含「解压」的错误，而不是静默 miss/panic。
        let (bad_file, bad_path) = temp_font_path("bad", "broken.ttf.gz");
        std::fs::write(&bad_file, [0x1f, 0x8b, 0x08, 0x00, 0xde, 0xad]).unwrap();
        let err = read_font_file(&bad_path).unwrap_err();
        assert!(err.contains("解压"), "错误信息应说明解压失败: {err}");

        let _ = std::fs::remove_dir_all(gz_file.parent().unwrap());
        let _ = std::fs::remove_dir_all(bad_file.parent().unwrap());
        clear_font_decompress_cache();
    }

    /// 注册自定义压缩字体：写逻辑路径也能注册成功，加载返回解压后的字体字节。
    #[test]
    fn registered_font_supports_compressed_storage() {
        let _guard = REGISTRY_TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        clear_registry();
        let original: Vec<u8> = vec![0x00, 0x01, 0x00, 0x00, 0xde, 0xad, 0xbe, 0xef];
        let (gz_file, gz_path) = temp_font_path("reg", "custom.ttf.gz");
        let logical = gz_path.trim_end_matches(".gz").to_string();
        std::fs::write(&gz_file, gzip_bytes(&original)).unwrap();

        assert_eq!(register_font("CompressedAlias", &logical), Ok(()));
        let loaded = load_registered_font_data();
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].0, "CompressedAlias");
        assert_eq!(loaded[0].2, original, "注册字体加载应返回解压后的字体字节");

        assert!(unregister_font("CompressedAlias"));
        clear_registry();
        let _ = std::fs::remove_dir_all(gz_file.parent().unwrap());
        clear_font_decompress_cache();
    }

    /// 路径变体展开与 Web 预检共用判据。
    #[test]
    fn font_storage_variants_and_matches() {
        assert_eq!(
            font_storage_variants("assets/fonts/msyh.ttc"),
            vec![
                "assets/fonts/msyh.ttc".to_string(),
                "assets/fonts/msyh.ttc.br".to_string(),
                "assets/fonts/msyh.ttc.gz".to_string(),
            ]
        );
        assert_eq!(
            font_storage_variants("assets/fonts/msyh.ttc.GZ"),
            vec!["assets/fonts/msyh.ttc.GZ"]
        );
        assert_eq!(
            font_storage_variants("assets/fonts/msyh.ttc.br"),
            vec!["assets/fonts/msyh.ttc.br"]
        );
        let cand = "assets/fonts/msyh.ttc";
        assert!(font_storage_matches(cand, "assets/fonts/msyh.ttc"));
        assert!(font_storage_matches(cand, "assets/fonts/msyh.ttc.br"));
        assert!(font_storage_matches(cand, "assets/fonts/msyh.ttc.gz"));
        assert!(!font_storage_matches(cand, "assets/fonts/other.ttc.gz"));
        // 已带压缩后缀的候选不再叠加后缀。
        assert!(font_storage_matches("a.ttf.gz", "a.ttf.gz"));
        assert!(!font_storage_matches("a.ttf.gz", "a.ttf.gz.gz"));
        clear_font_decompress_cache();
    }
}
