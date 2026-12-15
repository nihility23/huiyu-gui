set CARGO_HTTP_TIMEOUT=600
set CARGO_NET_RETRY=5
cargo publish -p huiyu-gui-common
cargo publish -p huiyu-gui-ui
cargo publish -p huiyu-gui-macros
cargo publish -p huiyu-gui-graphics
cargo publish -p huiyu-gui-render-tiny-skia
cargo publish -p huiyu-gui-render-vello-cpu
cargo publish -p huiyu-gui-render-wgpu
cargo publish -p huiyu-gui-core
cargo publish -p huiyu-gui-platform-desktop
cargo publish -p huiyu-gui-platform-android
cargo publish -p huiyu-gui-platform-web
cargo publish -p huiyu-gui-platform-ios
cargo publish -p huiyu-gui
