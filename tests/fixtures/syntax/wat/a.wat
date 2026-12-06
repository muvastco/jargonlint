(; zork block
   comment (; nested ;) ;)
(module
  ;; zork line comment
  (import "zork" "log" (func $log (param i32)))
  (memory 1)
  (data (i32.const 0) "zork text")
  (func $zork (export "zork") (param $count i32) (result i32)
    local.get $count
    i32.const 1
    i32.add)
)
