#import <Foundation/Foundation.h>

int main(int argc, char *argv[]) {
    @autoreleasepool {
        NSLog(@"Hello from real ARM64 iOS Objective-C compiled on Linux by BloodSim!");
        printf("BloodSim ObjC ARM64 OK (argc=%d)\n", argc);
    }
    return 0;
}
