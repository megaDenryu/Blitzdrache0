//! チャンネルの指す先: チャンネルが動かす対象の種類と対象。今は骨の回転だけである。保存の形にも種類の欄を入れる。骨の平行移動とシェイプキーの強さを、選択肢を足すだけで後から足すためである。
//! 参照: `_doc/設計/アニメーションの実装の設計.md` の判断4、`_doc/設計/アニメーションクリップのコアの実装の設計.md` の節「見込む変更」。

use blitz_design::{MValueObject, M不変Data};

use crate::骨の識別子;

/// チャンネルの指す先とは、チャンネルが動かす対象の種類と対象のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum チャンネルの指す先 {
    /// 骨1本の回転。
    骨の回転(骨の識別子),
}

impl M不変Data for チャンネルの指す先 {}
impl MValueObject for チャンネルの指す先 {}

impl チャンネルの指す先 {
    /// 指す骨。骨を指さない種類なら `None` を返す。骨を消したときに、その骨のチャンネルを見分けるために読む。
    pub fn 指す骨(&self) -> Option<骨の識別子> {
        match self {
            Self::骨の回転(骨) => Some(*骨),
        }
    }
}
