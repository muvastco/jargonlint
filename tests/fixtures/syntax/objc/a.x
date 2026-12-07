// zork comment
%hook ZorkView
- (void)layout { NSLog(@"zork string"); %orig; }
%end
