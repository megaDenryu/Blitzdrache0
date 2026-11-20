//! 属性の名前: 選択か、名前の付いたグループか、スキンウェイトか。

use blitz_design::{MValueObject, M不変Data};

use crate::グループの名前;

/// 属性の名前とは、属性が選択か、名前の付いたグループか、スキンウェイトのどれであるかを表す値のことである。選択を予約文字列で表すと利用者が付けたグループの名前とぶつかるので、専用の選択肢で持つ。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum 属性の名前 {
    /// 選択。手作業の箱が上の層へ渡す。
    選択,
    /// 名前の付いたグループ。
    グループ(グループの名前),
    /// スキンウェイト。頂点の領域にだけ置き、値の列はスキンウェイトである。
    スキンウェイト,
}

impl M不変Data for 属性の名前 {}
impl MValueObject for 属性の名前 {}
