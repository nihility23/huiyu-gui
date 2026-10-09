# Android 示例构建说明（huiyu-gui-example）

入口代码见 [`src/android.rs`](src/android.rs)：`android-activity`（native-activity 模式）加载本 crate 编译出的
`cdylib`（`libhuiyu_gui_example.so`）后回调 `android_main`，框架内部经
`EventLoopBuilderExtAndroid::with_android_app` 构建 winit 事件循环，其余流程与桌面一致。
资源（字体/图片）与 Web 一样在编译期 `include_bytes!` 内嵌，APK 无需打包 `assets/` 目录。

## 1. 前置工具链

```powershell
# Rust Android 交叉目标（按需追加 armv7/x86 等）
rustup target add aarch64-linux-android

# NDK（建议 r25+，含 LLVM 工具链与 platform 头文件）
#   安装后记录路径，例如 S:\SDK\ndk\25.1.8937393

# 交叉编译 + so 落位 jniLibs 的一键工具
cargo install cargo-ndk
```

## 2. 链接器配置

在**仓库根**创建 `.cargo/config.toml`（NDK 路径按实际修改；r23+ 使用统一 clang 驱动，
目标 API 通过 `--target=aarch64-linux-android21` 旗标传入）：

```toml
[target.aarch64-linux-android]
linker = "S:/SDK/ndk/25.1.8937393/toolchains/llvm/prebuilt/windows-x86_64/bin/aarch64-linux-android21-clang.cmd"
ar = "S:/SDK/ndk/25.1.8937393/toolchains/llvm/prebuilt/windows-x86_64/bin/llvm-ar"
rustflags = ["-C", "link-arg=-landroid", "-C", "link-arg=-llog", "-C", "link-arg=-lEGL", "-C", "link-arg=-lGLESv3"]
```

> 说明：`native-activity` 运行时依赖系统库 `libandroid/liblog/libEGL/libGLESv3`；
> winit/tiny-skia/softbuffer 均为纯 Rust 或按需 FFI，无需 STL。

## 3. 编译动态库

在仓库根执行（`-o` 指向 Android 工程的 jniLibs 目录）：

```powershell
cargo ndk -t arm64-v8a -p huiyu-gui-example -o app/src/main/jniLibs build --release
```

产物：`app/src/main/jniLibs/arm64-v8a/libhuiyu_gui_example.so`。

## 4. 最小 Android 工程（Gradle）

native-activity 模式无需 Java/Kotlin 代码，只需：

`app/src/main/AndroidManifest.xml`

```xml
<?xml version="1.0" encoding="utf-8"?>
<manifest xmlns:android="http://schemas.android.com/apk/res/android">
    <application android:label="Huiyu GUI 示例" android:hasCode="false">
        <activity android:name="android.app.NativeActivity"
                  android:exported="true"
                  android:configChanges="orientation|keyboardHidden|screenSize|density">
            <meta-data android:name="android.app.lib_name" android:value="huiyu_gui_example"/>
            <intent-filter>
                <action android:name="android.intent.action.MAIN"/>
                <category android:name="android.intent.category.LAUNCHER"/>
            </intent-filter>
        </activity>
    </application>
</manifest>
```

`app/build.gradle`（AGP 8.x 简例，`hasCode=false` 时仍需一个空 sourceSet 让打包器识别）：

```groovy
plugins { id "com.android.application" }
android {
    namespace "com.huiyu.gui.example"
    compileSdk 34
    defaultConfig {
        minSdk 21                      // 与 §2 链接器 android21 保持一致
        ndk { abiFilters "arm64-v8a" }
    }
}
```

随后 `./gradlew assembleDebug` 产出 APK，`adb install` 即可运行。

## 5. 本仓库验证状态

- ✅ `cargo check -p huiyu-gui-example --target aarch64-linux-android` 通过（代码层面可编译）。
- ⚠ 开发机当前**未安装 NDK**，未做真实链接与设备运行验证；如遇链接问题优先核对 §2 路径与 minSdk。
- 触摸事件由 winit Android 后端映射为鼠标语义事件，现有组件按桌面事件模型即可工作。
