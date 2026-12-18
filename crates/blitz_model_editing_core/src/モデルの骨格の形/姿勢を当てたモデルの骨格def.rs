//! @explain @purpose 姿勢を当てたモデルの骨格: 試しの姿勢を骨格へ当てた結果。骨の線・骨を拾う当たり・変形が、同じこの値を使う。

use std::collections::BTreeMap;

use blitz_design::{MValueObject, M不変Data};
use blitz_math::{ローカル, 位置, 変換};

use super::{姿勢を当てた骨, 骨の識別子};

/// @explain @contract 姿勢を当てたモデルの骨格とは、試しの姿勢を骨格へ当てた結果の、骨ごとのスキン行列と、姿勢での根と先の位置の組のことである。姿勢の解き方はコアの1か所(`試しの姿勢::calc姿勢を当てたモデルの骨格`)だけにある。
/// どの骨も回していなければ、スキン行列は恒等になり、根と先はバインド姿勢のままである。
#[derive(Debug, Clone, PartialEq)]
pub struct 姿勢を当てたモデルの骨格 {
    骨ごとの姿勢map: BTreeMap<骨の識別子, 姿勢を当てた骨>,
}

impl M不変Data for 姿勢を当てたモデルの骨格 {}
impl MValueObject for 姿勢を当てたモデルの骨格 {}

impl 姿勢を当てたモデルの骨格 {
    // @explain 骨ごとの姿勢を当てた骨から作る。姿勢の計算だけが使う。
    pub(crate) fn from骨ごとの姿勢map(骨ごとの姿勢map: BTreeMap<骨の識別子, 姿勢を当てた骨>) -> Self {
        Self { 骨ごとの姿勢map }
    }

    /// @explain 骨のスキン行列。バインド姿勢の位置を、姿勢での位置へ移す。骨格に無い骨なら `None` を返す。
    pub fn 骨のスキン行列(&self, 骨: 骨の識別子) -> Option<変換<ローカル, ローカル>> {
        self.骨ごとの姿勢map.get(&骨).map(姿勢を当てた骨::スキン行列)
    }

    pub fn 骨の根と先(&self, 骨: 骨の識別子) -> Option<(位置<ローカル>, 位置<ローカル>)> {
        self.骨ごとの姿勢map.get(&骨).map(姿勢を当てた骨::根と先)
    }
}
