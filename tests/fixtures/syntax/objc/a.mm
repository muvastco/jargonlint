// zork comment
#import <Foundation/Foundation.h>
@interface ZorkType : NSObject
@property (nonatomic) int zork_field;
- (void)zork_method:(int)zork_param;
@end
@implementation ZorkType
- (void)zork_method:(int)zork_param {
    NSString *zork_value = @"zork text";
    NSLog(@"%@", zork_value);
}
@end
