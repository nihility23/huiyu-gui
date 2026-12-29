set CARGO_HTTP_TIMEOUT=600
set CARGO_NET_RETRY=5
cargo publish -p huiyu-gui-build --registry crates-io
cargo publish -p huiyu-gui-common --registry crates-io
cargo publish -p huiyu-gui-ui --registry crates-io
cargo publish -p huiyu-gui-macros --registry crates-io
cargo publish -p huiyu-gui-graphics --registry crates-io
cargo publish -p huiyu-gui-render-tiny-skia --registry crates-io
cargo publish -p huiyu-gui-render-vello-cpu --registry crates-io
cargo publish -p huiyu-gui-render-wgpu --registry crates-io
cargo publish -p huiyu-gui-core --registry crates-io
cargo publish -p huiyu-gui-platform-desktop --registry crates-io
cargo publish -p huiyu-gui-platform-android --registry crates-io
cargo publish -p huiyu-gui-platform-web --registry crates-io
cargo publish -p huiyu-gui-platform-ios --registry crates-io
cargo publish -p huiyu-gui --registry crates-io
