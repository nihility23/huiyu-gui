// iOS 应用委托实现：建全屏 window → 异步派发 Rust 事件循环入口（UIApplicationMain 主 runloop
// 激活后再进 winit，避免嵌套 runloop 抢占）。Metal/CAMetalLayer 呈现层由 Rust platform-ios
// 在 winit 窗口的 rootViewController.view.layer 上挂载（见 huiyu-gui-platform-ios/metal_surface.rs）。
#import "AppDelegate.h"

// 由 Rust staticlib 导出的入口符号（app_main! 的 __huiyu_ios_entry::huiyu_ios_main）。
extern void huiyu_ios_main(void);

@implementation AppDelegate

- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    self.window = [[UIWindow alloc] initWithFrame:[UIScreen mainScreen].bounds];
    UIViewController *root = [[UIViewController alloc] init];
    root.view.layer.opaque = YES;
    self.window.rootViewController = root;
    [self.window makeKeyAndVisible];

    // 主 runloop 已就绪后（下一轮次）再启动 winit，确保 UIApplication 生命周期先完成。
    dispatch_async(dispatch_get_main_queue(), ^{
        huiyu_ios_main();
    });
    return YES;
}

- (void)applicationWillTerminate:(UIApplication *)application {
    // Rust 事件循环随进程退出回收；如需优雅关停，可在此投递关闭事件。
}

@end
