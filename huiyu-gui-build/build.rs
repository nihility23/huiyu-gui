//! 模板资源（打包脚本 / Gradle 壳工程 / Rust 编译期输入 / Web 宿主页与播放器库）均以
//! `include_str!` / `include_bytes!` 编译期内嵌进本 CLI：声明 `assets/` 为编译期输入，
//! 否则改了模板而 cargo 不重编，旧模板仍会被写进新生成的工程。

fn main() {
    println!("cargo:rerun-if-changed=assets");
}
