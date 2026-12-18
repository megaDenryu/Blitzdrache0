//! @explain 姿勢を当てた骨: 姿勢を当てたモデルの骨格が骨ごとに持つ、スキン行列と、姿勢での根と先。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::{ローカル, 位置, 変換};

/// @explain 姿勢を当てた骨とは、試しの姿勢を骨格へ当てたときの骨1本の、スキン行列(バインド姿勢の位置を姿勢の位置へ移す変換)と、姿勢での根と先の位置の組のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct 姿勢を当てた骨 {
    スキン行列: 変換<ローカル, ローカル>,
    根: 位置<ローカル>,
    先: 位置<ローカル>,
}

impl M不変Data for 姿勢を当てた骨 {}
impl MValueObject for 姿勢を当てた骨 {}

impl 姿勢を当てた骨 {
    // @explain スキン行列と、姿勢での根と先から作る。姿勢の計算だけが使う。
    pub(crate) fn fromスキン行列と根と先(スキン行列: 変換<ローカル, ローカル>, 根: 位置<ローカル>, 先: 位置<ローカル>) -> Self {
        Self { スキン行列, 根, 先 }
    }

    // @explain スキン行列。
    pub(crate) fn スキン行列(&self) -> 変換<ローカル, ローカル> {
        self.スキン行列
    }

    // @explain 姿勢での根と先の位置。
    pub(crate) fn 根と先(&self) -> (位置<ローカル>, 位置<ローカル>) {
        (self.根, self.先)
    }
}
