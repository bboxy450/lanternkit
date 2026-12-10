// Lanternkit — https://github.com/bboxy450/lanternkit (local until published)
// Origin and credit policy: ATTRIBUTION.md.
// Adapted from bboxy450-term-mobile apps/ios/main.m (https://github.com/bboxy450/bboxy450-term-mobile):
// its scene delegate, which hands winit's window to the scene iOS creates.
//
// iOS 27 stops an app that has not adopted the UIScene lifecycle. winit 0.30 makes a plain window
// when the app becomes active; this delegate puts that window into the connected scene.
#import <UIKit/UIKit.h>

@interface LanternSceneDelegate : UIResponder <UIWindowSceneDelegate>
@end

static UIWindowScene *connected;

static void adopt(id object) {
    if (connected == nil || ![object isKindOfClass:[UIWindow class]]) return;
    UIWindow *window = object;
    if (window.windowScene == nil) {
        window.windowScene = connected;
        [window makeKeyAndVisible];
    }
}

@implementation LanternSceneDelegate
- (void)scene:(UIScene *)scene willConnectToSession:(UISceneSession *)session
      options:(UISceneConnectionOptions *)options {
    if (![scene isKindOfClass:[UIWindowScene class]]) return;
    connected = (UIWindowScene *)scene;
    [NSNotificationCenter.defaultCenter addObserverForName:UIWindowDidBecomeVisibleNotification
        object:nil queue:nil usingBlock:^(NSNotification *note) { adopt(note.object); }];
}
- (void)sceneDidDisconnect:(UIScene *)scene {
    if (scene == connected) connected = nil;
}
@end

// Called from Rust so the linker keeps this file, and with it the delegate class.
void lanternkit_scene_link(void) {}
