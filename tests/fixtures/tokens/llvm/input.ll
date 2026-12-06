; zork module comment
source_filename = "zork.c"
target triple = "x86_64-pc-linux-gnu"

@.str = private unnamed_addr constant [5 x i8] c"zork\00", align 1

define dso_local i32 @zork(i32 noundef %count) {
entry:
  %sum = add nsw i32 %count, 1
  %cmp = icmp sgt i32 %sum, 0
  br i1 %cmp, label %then, label %else
then:
  ret i32 %sum
else:
  ret i32 0
}

declare i32 @puts(ptr noundef)
!0 = !{!"zork version"}
