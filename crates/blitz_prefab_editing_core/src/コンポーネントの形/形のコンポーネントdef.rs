//! @explain @contract @see 形のコンポーネント: Transform付きゲームオブジェクトに形を持たせるコンポーネント。形を値で持たず、形Mapの形を識別子で指す。2つ以上のゲームオブジェクトが同じ形を指してよい。
//! 参照: `_doc/設計/パーツとゲームの物の木.md` の判断1。

use blitz_design::{MValueObject, M不変Data};
use blitz_model_editing_core::形の識別子;

/// @proof 形のコンポーネントとは、形Mapの形1つを識別子で指し、その形をゲームオブジェクトの空間に置くコンポーネントのことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 形のコンポーネント(形の識別子);

impl M不変Data for 形のコンポーネント {}
impl MValueObject for 形のコンポーネント {}

impl 形のコンポーネント {
    pub const fn from形(形: 形の識別子) -> Self {
        Self(形)
    }

    pub const fn 形(&self) -> 形の識別子 {
        self.0
    }

    /// @explain 指す形を1つだけ持つ列。コンポーネントの種類をまたいで指す形を数えるときに使う。
    pub fn 指す形list(&self) -> &[形の識別子] {
        std::slice::from_ref(&self.0)
    }
}
