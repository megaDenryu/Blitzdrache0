//! 形を持たない木のparseError: ノードの列のバイト列から、形を持たない木を作れない理由。

use blitz_design::{MValueObject, M不変Data};

use crate::{ゲームオブジェクトの木の生成Error, ゲームオブジェクトの識別子, プレハブの値の確認Error};

/// 形を持たない木のparseErrorとは、ノードの列のバイト列が JSON として読めないか、値か木の不変条件か「形を持たない」を破っていて、形を持たない木を作れない理由のことである。
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum 形を持たない木のparseError {
    /// バイト列が、ノードの列の JSON として読めない。
    #[error("ノードの列を JSON として読めない: {説明}")]
    JSONとして読めない {
        /// 読めなかった理由の文。
        説明: String,
    },
    /// ノード1つの値(名前・ローカル変換・参照先の表記・コンポーネント)が使えない。
    #[error("ノードの値の確認に落ちた: {0}")]
    値の確認に落ちた(#[from] プレハブの値の確認Error),
    /// ノードの列が、ゲームオブジェクトの木の不変条件を破る。
    #[error("ゲームオブジェクトの木を作れない: {0}")]
    木を作れない(#[from] ゲームオブジェクトの木の生成Error),
    /// 形のコンポーネントを持つゲームオブジェクトがある。
    #[error("ゲームオブジェクト{}が形のコンポーネントを持つ", .ゲームオブジェクト.番号())]
    形を持つゲームオブジェクトがある {
        /// 形のコンポーネントを持つゲームオブジェクト。
        ゲームオブジェクト: ゲームオブジェクトの識別子,
    },
}

impl M不変Data for 形を持たない木のparseError {}
impl MValueObject for 形を持たない木のparseError {}

impl From<serde_json::Error> for 形を持たない木のparseError {
    fn from(理由: serde_json::Error) -> Self {
        Self::JSONとして読めない { 説明: 理由.to_string() }
    }
}
