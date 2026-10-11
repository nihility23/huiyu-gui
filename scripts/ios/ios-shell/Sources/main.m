// iOS 壳工程 Objective-C 入口。
//
// 生命周期模型（标准 iOS）：main.m 驱动 UIApplicationMain，指定 AppDelegate 为委托；
// AppDelegate 在 didFinishLaunchingWithOptions 内创建全屏 UIWindow/UIViewController 后，
// 调用 Rust 导出符号 huiyu_ios_main（app_main! 的 __huiyu_ios_entry）构建并运行 winit 事件循环。
//
// 说明：winit 的 iOS 后端要求在 UIApplication 已就绪（即 didFinishLaunching 之后）启动其
// 事件循环，故由 ObjC 拥有 UIApplicationMain、Rust 拥有 winit run_app，是最稳的接线方式。
#import <UIKit/UIKit.h>
#import "AppDelegate.h"

int main(int argc, char *argv[]) {
    @autoreleasepool {
        return UIApplicationMain(argc, argv, nil, NSStringFromClass([AppDelegate class]));
    }
}
