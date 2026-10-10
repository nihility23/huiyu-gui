// iOS 应用委托：持有全屏 UIWindow/UIViewController，作为 winit/Metal 呈现的宿主视图。
#import <UIKit/UIKit.h>

@interface AppDelegate : UIResponder <UIApplicationDelegate>
@property(strong, nonatomic) UIWindow *window;
@end
