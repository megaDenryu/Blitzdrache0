//! 描く前の道具Kind: 描く前に揃えるメソッドが、今の道具か、ほかの道具かを渡す値。世界とモデルの契約と、登録した道具の一覧が使う。

use blitz_design::{MValueObject, M不変Data};

/// 描く前の道具Kindとは、今の道具（左ボタンの押し下げを受けた道具、押していなければ編集モードの道具）と、ほかの道具の区別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum 描く前の道具Kind {
    /// 描画前に最後に揃える道具。
    今の道具,
    /// 今の道具より先に登録順で揃える道具。
    ほかの道具,
}

impl M不変Data for 描く前の道具Kind {}
impl MValueObject for 描く前の道具Kind {}
