//! @purpose @contract @see 削除できるもの: Delete と一覧の「削除する」の行が消す対象。この型が1回の判定(`判定する`)で答え、メニューの行の可否と Delete の振り分けとキーの照合の範囲が、同じこの答えを読む。
//! @contract 映す側が映しているプレハブのときは、見えないシーンの選んでいるものを消さない。シーンのファイルそのものは消せないので、選んでいても無しである(設計書 `_doc/設計/シーン構造の実装の設計.md` の判断13)。

use blitz_chunk_editing_view::{チャンク編集のパネル, 選んでいるシーンの物};
use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::開いているファイルの管理;
use blitz_model_editing_view::シーンビューの見せ方;
use blitz_model_editing_view::骨の操作の押下;

use super::super::道具の層::{パネルの値の変更の依頼, 道具の操作Result, 道具へ渡したセッション, 選んだゲームオブジェクトへの操作, 選んだゲームオブジェクトへの操作Kind};
use super::ファイルを映すパネルの持ち主の集まり;
use crate::シーンビューの集まりdef::{映す側とシーンの有無, 映す側の選び};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in super::super) enum 削除できるもの {
    選んだ骨(骨の操作の押下),
    ゲームオブジェクト(選んだゲームオブジェクトへの操作),
    シーンの選んでいるもの,
    無し,
}

impl M不変Data for 削除できるもの {}
impl MValueObject for 削除できるもの {}

impl 削除できるもの {
    pub(in super::super) fn 判定する(
        判定材料: 映す側とシーンの有無, ファイルを映すパネル: &ファイルを映すパネルの持ち主の集まり, 道具: &チャンク編集のパネル, 開いているファイルの管理: &開いているファイルの管理
    ) -> Self {
        let 選び = ファイルを映すパネル.calc映す側の選び(判定材料.映す側(), 道具.選択対象パネル());
        match &選び {
            映す側の選び::映しているプレハブ { .. } => ファイルを映すパネル
                .findモデル編集のパネル()
                .and_then(|パネル| パネル.find選んだ骨を消すボタンの押下(道具.モード(), 開いているファイルの管理))
                .map(Self::選んだ骨)
                .or_else(|| 選んだゲームオブジェクトへの操作::find(&選び, シーンビューの見せ方::from今の編集モード(道具.モード()), 選んだゲームオブジェクトへの操作Kind::消す).map(Self::ゲームオブジェクト))
                .unwrap_or(Self::無し),
            映す側の選び::シーン(Some(選んでいるシーンの物::シーンのファイル) | None) | 映す側の選び::無し => Self::無し,
            映す側の選び::シーン(Some(_)) => Self::シーンの選んでいるもの,
        }
    }

    pub(in super::super) fn 削除できるものがあるか(self) -> bool {
        match self {
            Self::選んだ骨(_) | Self::ゲームオブジェクト(_) | Self::シーンの選んでいるもの => true,
            Self::無し => false,
        }
    }
}

impl 削除できるもの {
    pub(in super::super) fn 消す(self, mut 道具: 道具へ渡したセッション<'_>) -> 道具の操作Result {
        match self {
            Self::選んだ骨(押下) => 道具の操作Result::パネルの値の変更を求めた(パネルの値の変更の依頼::骨の操作のボタンを押す(押下)),
            Self::ゲームオブジェクト(操作) => 道具.apply選んだゲームオブジェクトへの操作(操作),
            Self::シーンの選んでいるもの => 道具.選んでいるものを消す(),
            Self::無し => 道具の操作Result::表示は変わらない,
        }
    }
}
