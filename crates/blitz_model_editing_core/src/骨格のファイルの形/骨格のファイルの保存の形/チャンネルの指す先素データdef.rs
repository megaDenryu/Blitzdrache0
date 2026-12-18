// @explain @purpose @see チャンネルの指す先素データ: チャンネルの指す先の保存の形。種類の欄を持つ形で書く。骨の平行移動とシェイプキーの強さを、選択肢を足すだけで後から足すためである。
// 参照: `_doc/設計/アニメーションの実装の設計.md` の判断4、`_doc/設計/アニメーションクリップのコアの実装の設計.md` の判断B9。

use serde::{Deserialize, Serialize};

use crate::{チャンネルの指す先, 骨の識別子};

#[derive(Serialize, Deserialize)]
#[serde(tag = "種類")]
pub(super) enum チャンネルの指す先素データ {
    骨の回転 { 骨: u32 },
}

impl チャンネルの指す先素データ {
    pub(super) fn from指す先(指す先: チャンネルの指す先) -> Self {
        match 指す先 {
            チャンネルの指す先::骨の回転(骨) => Self::骨の回転 { 骨: 骨.番号() },
        }
    }

    pub(super) fn to指す先(&self) -> チャンネルの指す先 {
        match self {
            Self::骨の回転 { 骨 } => チャンネルの指す先::骨の回転(骨の識別子::from番号(*骨)),
        }
    }
}
