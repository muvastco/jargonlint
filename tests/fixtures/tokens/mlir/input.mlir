// zork module comment
module attributes {zork.name = "zork"} {
  func.func @zork(%arg0: tensor<4xf32>, %count: index) -> tensor<4xf32> {
    %0 = arith.constant dense<1.0> : tensor<4xf32>
    %1 = arith.addf %arg0, %0 : tensor<4xf32>
    return %1 : tensor<4xf32>
  }
}
#map = affine_map<(d0) -> (d0 + 1)>
