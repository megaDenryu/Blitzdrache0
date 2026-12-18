//! @explain @purpose @contract 重ね描きの線と三角形の頂点1つ。世界の中の位置と色を持つ。
//! 位置を大域ワールド位置で持つのは、エディターの世界の座標が単精度で表せない広さに達しうるためであり、
//! カメラ相対位置へ変換するのは、レンダラーがそのフレームのカメラ大域原点を知った時点の1か所だけである。

use blitz_math::大域ワールド位置;

use super::重ね描きの色;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 重ね描きの頂点 {
    位置: 大域ワールド位置,
    色: 重ね描きの色,
}

impl 重ね描きの頂点 {
    pub const fn new(位置: 大域ワールド位置, 色: 重ね描きの色) -> Self {
        Self { 位置, 色 }
    }

    pub fn 位置(&self) -> 大域ワールド位置 {
        self.位置
    }

    pub fn 色(&self) -> 重ね描きの色 {
        self.色
    }
}
