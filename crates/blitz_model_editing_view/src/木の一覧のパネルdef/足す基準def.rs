//! 足す基準: 木の一覧で物を足すとき、足す位置(基準のゲームオブジェクトの次の兄弟)の基準を、どこから取るかの区別。

use blitz_design::{MValueObject, M不変Data};
use blitz_prefab_editing_core::ゲームオブジェクトの識別子;

/// 足す基準とは、足す位置の基準のゲームオブジェクトを、パネルの今の選びから取るか、右クリックした行から取るかの区別のことである。右クリックだけでは選びを替えないので、右クリックの入口は行の識別子を持つ。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum 足す基準 {
    /// パネルの選んでいるゲームオブジェクト(「足す」のメニュー)。
    今の選び,
    /// 右クリックした行のゲームオブジェクト。
    右クリックした行(ゲームオブジェクトの識別子),
}

impl M不変Data for 足す基準 {}
impl MValueObject for 足す基準 {}

impl 足す基準 {
    /// 基準のゲームオブジェクト。今の選びなら、渡された選びである。
    pub(super) fn calc基準(&self, 今の選び: Option<ゲームオブジェクトの識別子>) -> Option<ゲームオブジェクトの識別子> {
        match self {
            Self::今の選び => 今の選び,
            Self::右クリックした行(行) => Some(*行),
        }
    }
}
