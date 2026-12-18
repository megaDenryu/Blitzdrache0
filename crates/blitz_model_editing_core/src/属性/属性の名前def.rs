//! @explain 属性の名前: 選択か、名前の付いたグループか、スキンウェイトか、UV か、材質か。

use blitz_design::{MValueObject, M不変Data};

use crate::グループの名前;

/// @explain @purpose 属性の名前とは、属性が選択か、名前の付いたグループか、スキンウェイトか、UV か、材質のどれであるかを表す値のことである。選択を予約文字列で表すと利用者が付けたグループの名前とぶつかるので、専用の選択肢で持つ。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum 属性の名前 {
    /// @explain 選択。手動編集の層が上の層へ渡す。
    選択,
    グループ(グループの名前),
    /// @contract スキンウェイト。頂点の領域にだけ置き、値の列はスキンウェイトである。
    スキンウェイト,
    /// @contract UV。面の角の領域にだけ置き、値の列は面の角の UV である。UV の組は1つだけ持つ。
    UV,
    /// @contract 材質。面の領域にだけ置き、値の列は面の材質である。材質の層が置く。
    材質,
}

impl M不変Data for 属性の名前 {}
impl MValueObject for 属性の名前 {}
