//! @explain @external 静的TRS: glTFノードのバインド時ローカル姿勢(アニメーション適用前の値)。

use blitz_math::{クォータニオン, ローカル, 位置, 軸ごとの倍率};

/// @explain @external @purpose 平行移動・回転・スケールの組。
///
/// アニメーションチャンネルが無い成分の既定値として使う(判断49: glTF仕様では
/// チャンネルが無いプロパティはこのバインド時静的値を使う。恒等ではない)。
/// 構築後は値が変わらない。3つの成分を別の型で持つため、取り違えると型が通らない。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 静的TRS {
    平行移動: 位置<ローカル>,
    回転: クォータニオン<ローカル, ローカル>,
    スケール: 軸ごとの倍率,
}

impl Default for 静的TRS {
    /// @explain 移動なし・回転なし・等倍の姿勢。
    fn default() -> Self {
        Self::new(位置::zero(), クォータニオン::恒等(), 軸ごとの倍率::等倍())
    }
}

impl 静的TRS {
    pub fn new(平行移動: 位置<ローカル>, 回転: クォータニオン<ローカル, ローカル>, スケール: 軸ごとの倍率) -> Self {
        Self { 平行移動, 回転, スケール }
    }

    pub fn 平行移動(&self) -> 位置<ローカル> {
        self.平行移動
    }

    pub fn 回転(&self) -> クォータニオン<ローカル, ローカル> {
        self.回転
    }

    pub fn スケール(&self) -> 軸ごとの倍率 {
        self.スケール
    }
}
