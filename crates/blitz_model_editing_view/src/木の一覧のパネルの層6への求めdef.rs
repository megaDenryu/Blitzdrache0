//! 木の一覧のパネルが層6へ渡す、ファイルの選択を伴う求め。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::開いている編集ファイルの識別子;
use blitz_prefab_editing_core::持ち込む先;

/// 木の一覧のパネルの層6への求めとは、木の一覧のパネルが層6に実行を求める、ファイルの選択を伴う操作の値である。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum 木の一覧のパネルの層6への求め {
    /// glTF ファイルを選び、指定されたプレハブの位置へ取り込む。
    取り込むglTFファイルを選んで取り込む {
        /// 取り込み先のプレハブの識別子。
        プレハブ: 開いている編集ファイルの識別子,
        /// 部分木を足す親と位置。
        持ち込む先: 持ち込む先,
    },
}

impl M不変Data for 木の一覧のパネルの層6への求め {}
impl MValueObject for 木の一覧のパネルの層6への求め {}
