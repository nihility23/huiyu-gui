// iOS 应用委托实现：建全屏 window → 异步派发 Rust 事件循环入口（UIApplicationMain 主 runloop
// 激活后再进 winit，避免嵌套 runloop 抢占）。Metal/CAMetalLayer 呈现层由 Rust platform-ios
// 在 winit 窗口的 rootViewController.view.layer 上挂载（见 huiyu-gui-platform-ios/metal_surface.rs）。
#import "AppDelegate.h"
#import <AVFoundation/AVFoundation.h>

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

    // 麦克风采集（cpal → CoreAudio RemoteIO）要求 AVAudioSession 处于可录音类别；cpal 只负责
    // 开 AudioUnit、不配置 session，若沿用默认 SoloAmbient 采集会拿不到数据。故由壳在启动时
    // 统一配置：PlayAndRecord + DefaultToSpeaker（播放仍走外放）+ MixWithOthers（不打断其他 App）。
    // 仅在真正开流时才弹麦克风授权框，此处配置类别/激活会话本身不触发权限提示。
    NSError *sessionError = nil;
    AVAudioSession *session = [AVAudioSession sharedInstance];
    [session setCategory:AVAudioSessionCategoryPlayAndRecord
             withOptions:AVAudioSessionCategoryOptionDefaultToSpeaker | AVAudioSessionCategoryOptionMixWithOthers
                   error:&sessionError];
    if (sessionError) {
        NSLog(@"[huiyu] AVAudioSession setCategory 失败: %@", sessionError);
    }
    sessionError = nil;
    [session setActive:YES error:&sessionError];
    if (sessionError) {
        NSLog(@"[huiyu] AVAudioSession setActive 失败: %@", sessionError);
    }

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
