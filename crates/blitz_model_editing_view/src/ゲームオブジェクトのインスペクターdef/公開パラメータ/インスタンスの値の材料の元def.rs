//! @explain @contract プレハブを映すときとシーンを映すときの両方で、置いたインスタンスの公開パラメータの値の区画を組み立てるために借りる値。外側のプレハブが持つ宣言と照らし合わせは含まず、参照先の値を読む材料だけを持つ。

use blitz_editor_core::{開いているファイルの管理, 開いている編集ファイルの識別子};
use blitz_game_catalog::目録;
use blitz_prefab_editing_core::公開パラメータの値;

use crate::コンポーネントの欄の値の変換::to値の表記;

/// @explain インスタンスの値の材料の元とは、置いたインスタンスの公開パラメータの値の区画を組み立てるために借りる、映しているファイルの識別子と目録と開いているファイルの管理の組のことである。
#[derive(Clone, Copy)]
pub(in super::super) struct インスタンスの値の材料の元<'借りた> {
    pub(in super::super) ファイル: 開いている編集ファイルの識別子,
    pub(in super::super) 目録: Option<&'借りた 目録>,
    pub(in super::super) 管理: &'借りた 開いているファイルの管理,
}

impl インスタンスの値の材料の元<'_> {
    pub(in super::super) fn to公開パラメータの値の表記(&self, 値: &公開パラメータの値) -> String {
        match 値 {
            公開パラメータの値::欄の値(値) => to値の表記(値),
            公開パラメータの値::プレハブの参照(先) => self
                .管理
                .アセットの識別子の表()
                .find項目(*先)
                .map_or_else(|| "プロジェクトに参照先がありません。".to_owned(), |項目| 項目.相対パス().to斜線で区切った表記()),
        }
    }
}
