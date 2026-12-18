//! @explain @purpose コマンドの適用Result: 型付きのコマンドを開いている編集ファイルへ適用した結果の区別。適用したか、適用できなかったかを型で返し、呼ぶ側が適用した後にファイルの中身を調べ直さずに、絵が変わったかを判断できるようにする。

use blitz_design::{MResult, M不変Data};
use blitz_editor_view::{お知らせの文, 画面の文};

use crate::お知らせ欄への命令def::お知らせ欄への命令;

/// @explain コマンドの適用Resultとは、型付きのコマンドを開いている編集ファイルへ適用した結果が、適用したか、適用できなかったかと、どちらの場合もお知らせ欄への命令のListの組のことである。
#[must_use]
#[derive(Clone)]
pub(crate) enum コマンドの適用Result {
    /// @explain 適用した。知らせは自動保存の失敗である(同期できていれば空)。
    適用した {
        知らせlist: Vec<お知らせ欄への命令>,
    },
    /// @explain @contract 適用できなかった。編集中のファイルは何も変わっていない。知らせは適用できなかった理由の1件である。
    適用できなかった {
        知らせlist: Vec<お知らせ欄への命令>,
    },
}

impl M不変Data for コマンドの適用Result {}
impl MResult for コマンドの適用Result {}

impl コマンドの適用Result {
    /// @explain @contract 適用の結果が持つ、お知らせ欄への命令のList。前の失敗と案内を消すのは、利用者の次の操作を受けたお知らせ欄の持ち主である。
    pub(crate) fn into知らせlist(self) -> Vec<お知らせ欄への命令> {
        match self {
            Self::適用した { 知らせlist } | Self::適用できなかった { 知らせlist } => 知らせlist,
        }
    }

    /// @explain 通ったときだけ末尾に完了のお知らせを足した、お知らせ欄への命令のList。適用できなかったなら、完了も消す命令も足さず、そのまま返す。
    pub(crate) fn into通ったら完了を知らせる知らせlist(self, 完了のお知らせの文: 画面の文) -> Vec<お知らせ欄への命令> {
        let 通ったか = matches!(self, Self::適用した { .. });
        let 知らせlist = self.into知らせlist();
        if 通ったか {
            知らせlist.into_iter().chain(std::iter::once(お知らせ欄への命令::完了を知らせる(お知らせの文::from起きたことだけ(完了のお知らせの文)))).collect()
        } else {
            知らせlist
        }
    }
}
