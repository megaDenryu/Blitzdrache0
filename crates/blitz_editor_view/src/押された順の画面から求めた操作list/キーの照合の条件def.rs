//! @contract @explain キーの照合の条件: 持ち主の画面が描画ごとに渡す、キーで求めてよい範囲と、再生の有無と、編集の受け付けと、右ボタンの見回しの状態の組。
//! egui を実行する前の Tab キーの照合と、描画中のキーの照合が、同じ1つの値を読む。4つはいつも揃って照合へ渡るため、1つの値にする。列はこの値のコピーを持たない。

use blitz_design::{MValueObject, M不変Data};

use crate::画面から求めた操作def::キーで求めてよい範囲Kind;
use crate::{再生の有無, 右ボタンの見回しの状態, 編集の受け付け};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct キーの照合の条件 {
    範囲: キーで求めてよい範囲Kind,
    再生の有無: 再生の有無,
    編集の受け付け: 編集の受け付け,
    見回し: 右ボタンの見回しの状態,
}

impl M不変Data for キーの照合の条件 {}
impl MValueObject for キーの照合の条件 {}

impl キーの照合の条件 {
    pub(crate) fn new(範囲: キーで求めてよい範囲Kind, 再生の有無: 再生の有無, 編集の受け付け: 編集の受け付け, 見回し: 右ボタンの見回しの状態) -> Self {
        Self {
            範囲, 再生の有無, 編集の受け付け, 見回し
        }
    }

    pub(crate) fn 範囲(&self) -> キーで求めてよい範囲Kind {
        self.範囲
    }

    /// @explain 再生の有無。再生を持たないあいだ、再生の行を当てない。
    pub(crate) fn 再生の有無(&self) -> 再生の有無 {
        self.再生の有無
    }

    /// @explain 編集の受け付け。受け付けない操作に当たったキーは、入力から消す。
    pub(crate) fn 編集の受け付け(&self) -> 編集の受け付け {
        self.編集の受け付け
    }

    /// @explain 右ボタンの見回しの状態。見回しているあいだ、Ctrl を伴わないショートカットは照合せず、入力から消す。
    pub(crate) fn 見回し(&self) -> 右ボタンの見回しの状態 {
        self.見回し
    }
}
