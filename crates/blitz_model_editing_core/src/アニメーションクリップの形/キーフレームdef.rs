//! @explain @contract @see キーフレーム: チャンネルの中の1点の、時刻と骨の局所の回転とキーフレームの補間Kindの組。回転は人が置いた値そのままであり、符号をそろえる前の値である。
//! 時刻の範囲の不変条件は、キーフレームを持つアニメーションクリップの側が持つ。
//! 参照: `_doc/設計/アニメーションの実装の設計.md` の判断4。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::{クォータニオン, 骨の局所};

use super::{アニメーションクリップの中の時刻, キーフレームの補間Kind};

/// @explain キーフレームとは、時刻と、骨の局所の軸で表した回転(試しの姿勢と同じ型)と、次のキーフレームまでのキーフレームの補間Kindの組のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct キーフレーム {
    時刻: アニメーションクリップの中の時刻,
    回転: クォータニオン<骨の局所, 骨の局所>,
    補間kind: キーフレームの補間Kind,
}

impl M不変Data for キーフレーム {}
impl MValueObject for キーフレーム {}

impl キーフレーム {
    pub fn from時刻と回転と補間kind(時刻: アニメーションクリップの中の時刻, 回転: クォータニオン<骨の局所, 骨の局所>, 補間kind: キーフレームの補間Kind) -> Self {
        Self { 時刻, 回転, 補間kind }
    }

    pub fn 時刻(&self) -> アニメーションクリップの中の時刻 {
        self.時刻
    }

    /// @explain 人が置いた回転(符号をそろえる前の値)。
    pub fn 回転(&self) -> クォータニオン<骨の局所, 骨の局所> {
        self.回転
    }

    /// @explain 次のキーフレームまでの回転の求め方。
    pub fn 補間kind(&self) -> キーフレームの補間Kind {
        self.補間kind
    }

    // @explain 回転だけを置き換えたキーフレーム。同じ時刻に置き直すときに、人が付けた補間Kindを残すために使う。
    #[must_use]
    pub(crate) fn with回転(self, 回転: クォータニオン<骨の局所, 骨の局所>) -> Self {
        Self { 回転, ..self }
    }

    // @explain キーフレームの補間Kindだけを置き換えたキーフレーム。
    #[must_use]
    pub(crate) fn with補間kind(self, 補間kind: キーフレームの補間Kind) -> Self {
        Self { 補間kind, ..self }
    }

    // @explain 時刻だけを置き換えたキーフレーム。キーフレームを動かすときに使う。
    #[must_use]
    pub(crate) fn with時刻(self, 時刻: アニメーションクリップの中の時刻) -> Self {
        Self { 時刻, ..self }
    }
}
