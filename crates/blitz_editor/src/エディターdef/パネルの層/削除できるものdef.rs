//! 削除できるもの: Delete と一覧の「削除する」の行が消す先。入力を受けるパネルの組が1回の判定で答え、メニューの行の可否と Delete の振り分けとキーの照合の範囲が、同じこの答えを読む。
//! 宛先のファイルがシーンビューが映しているモデルのときは、見えない世界の選んでいるものを消さないため、選んだ骨か無いのどちらかである。

use blitz_design::{MValueObject, M不変Data};
use blitz_model_editing_view::骨の操作の押下;

/// 削除できるものとは、Delete が消す、宛先のファイルがシーンビューが映しているモデルのときの選んだ骨(骨格の欄の「選んだ骨を消す」のボタンと同じ押下)・宛先がそれ以外で世界のファイルを開いているときの世界の選んでいるもの・どちらも無いのどれか1つのことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in super::super) enum 削除できるもの {
    選んだ骨(骨の操作の押下),
    世界の選んでいるもの,
    無い,
}

impl M不変Data for 削除できるもの {}
impl MValueObject for 削除できるもの {}

impl 削除できるもの {
    /// 削除できるものがあるか。一覧の「削除する」の行と Delete を押せるかは、この答えで決まる。
    pub(in super::super) fn 削除できるものがあるか(self) -> bool {
        match self {
            Self::選んだ骨(_) | Self::世界の選んでいるもの => true,
            Self::無い => false,
        }
    }
}
