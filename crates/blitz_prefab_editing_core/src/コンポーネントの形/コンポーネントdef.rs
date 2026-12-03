//! コンポーネント: Transform付きゲームオブジェクトに付ける、値だけを持つ Rust の値。振る舞いを持たず、実行中に付け外ししない。エディターでは値として付け外しする。
//! 参照: `_doc/設計/パーツとゲームの物の木.md` の判断11。

use blitz_design::{MValueObject, M不変Data};
use blitz_model_editing_core::形の識別子;

use super::{コンポーネントKind, 形のコンポーネント};

/// コンポーネントとは、Transform付きゲームオブジェクトに付ける、値だけを持つ値のことである。第1段階の選択肢は形のコンポーネントだけである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum コンポーネント {
    /// 形のコンポーネント。
    形(形のコンポーネント),
}

impl M不変Data for コンポーネント {}
impl MValueObject for コンポーネント {}

impl コンポーネント {
    /// コンポーネントの種類。
    pub fn 種類(&self) -> コンポーネントKind {
        match self {
            Self::形(_) => コンポーネントKind::形,
        }
    }

    /// 形のコンポーネントなら、指す形。ほかの種類なら None を返す。
    pub fn 指す形(&self) -> Option<形の識別子> {
        match self {
            Self::形(形のコンポーネント) => Some(形のコンポーネント.形()),
        }
    }

    // 指す形を、渡した対応で置き換えたコンポーネント。部分木を複製するときに、コピーした形を指させるために使う。対応に無い形はそのままにする。
    #[must_use]
    pub(crate) fn with指す形を置き換えた(self, 置き換え: impl Fn(形の識別子) -> 形の識別子) -> Self {
        match self {
            Self::形(形のコンポーネント) => Self::形(形のコンポーネント::from形(置き換え(形のコンポーネント.形()))),
        }
    }
}
