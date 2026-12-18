// @explain @see キーフレームの補間素データ: キーフレームの補間Kindの保存の形。選択肢の名前をそのまま文字列で書く。
// 参照: `_doc/設計/アニメーションクリップのコアの実装の設計.md` の判断B9。

use serde::{Deserialize, Serialize};

use crate::キーフレームの補間Kind;

#[derive(Serialize, Deserialize)]
pub(super) enum キーフレームの補間素データ {
    一定,
    線形,
    滑らか,
}

impl キーフレームの補間素データ {
    pub(super) fn from補間kind(補間kind: キーフレームの補間Kind) -> Self {
        match 補間kind {
            キーフレームの補間Kind::一定 => Self::一定,
            キーフレームの補間Kind::線形 => Self::線形,
            キーフレームの補間Kind::滑らか => Self::滑らか,
        }
    }

    pub(super) fn to補間kind(&self) -> キーフレームの補間Kind {
        match self {
            Self::一定 => キーフレームの補間Kind::一定,
            Self::線形 => キーフレームの補間Kind::線形,
            Self::滑らか => キーフレームの補間Kind::滑らか,
        }
    }
}
