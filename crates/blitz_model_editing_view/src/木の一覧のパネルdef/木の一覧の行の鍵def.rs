//! @explain @purpose @see 木の一覧の行の鍵: 木の一覧の行を見分ける値。区切りの行(世界のチャンクの行)は区切りの鍵で、ゲームオブジェクトの行はゲームオブジェクトの識別子で見分ける。世界ではどの区切りの根も識別子0 なので、区切りの行を識別子で見分けられないためである(設計書 `_doc/設計/世界の木の実装の設計.md` の判断1)。
//! 閉じている行を覚えるのに使う。

use blitz_design::{MValueObject, M不変Data};
use blitz_prefab_editing_core::ゲームオブジェクトの識別子;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum 木の一覧の行の鍵<鍵> {
    /// @explain 区切りの行。区切りの根がゲームオブジェクトでない木(世界)の、区切りの根の行である。
    区切り(鍵),
    ゲームオブジェクト(ゲームオブジェクトの識別子),
}

impl<鍵: M不変Data> M不変Data for 木の一覧の行の鍵<鍵> {}
impl<鍵: MValueObject> MValueObject for 木の一覧の行の鍵<鍵> {}
