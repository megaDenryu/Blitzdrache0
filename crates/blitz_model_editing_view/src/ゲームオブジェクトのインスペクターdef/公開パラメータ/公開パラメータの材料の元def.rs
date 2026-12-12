//! インスペクターの公開パラメータの区画を組み立てるために借りる値。

use blitz_editor_core::{開いているファイルの管理, 開いている編集ファイルの識別子};
use blitz_game_catalog::目録;
use blitz_prefab_editing_core::{アセットの識別子, ゲームオブジェクトの識別子, プレハブ, 公開パラメータの宣言, 公開パラメータの対象};

use super::公開パラメータの宣言欄def::公開パラメータの宣言欄;
use crate::プレハブの照らし合わせdef::プレハブの照らし合わせ;

pub(in super::super) struct 公開パラメータの材料の元<'借りた> {
    pub(in super::super) ファイル: 開いている編集ファイルの識別子,
    pub(in super::super) プレハブ: &'借りた プレハブ,
    pub(in super::super) 目録: Option<&'借りた 目録>,
    pub(in super::super) 照らし合わせ: Option<&'借りた プレハブの照らし合わせ>,
    pub(in super::super) 管理: &'借りた 開いているファイルの管理,
}

impl 公開パラメータの材料の元<'_> {
    pub(in super::super) fn 切り替えの欄(&self, 対象: 公開パラメータの対象) -> 公開パラメータの宣言欄 {
        let 宣言 = self.プレハブ.公開パラメータの宣言の表().values().find(|宣言| 宣言.対象 == 対象);
        self.calc宣言欄(Some(対象), 宣言)
    }

    pub(in super::super) fn 宣言欄list(&self, 対象の物: Option<ゲームオブジェクトの識別子>) -> Vec<(String, 公開パラメータの宣言欄)> {
        self.プレハブ
            .公開パラメータの宣言の表()
            .values()
            .filter(|宣言| 対象の物.is_none_or(|物| 物 == 宣言.対象.ゲームオブジェクト()))
            .map(|宣言| (self.calc対象の表示(&宣言.対象), self.calc宣言欄(None, Some(宣言))))
            .collect()
    }

    pub(in super::super) fn find宣言済みの切り替えの欄(&self, 対象: 公開パラメータの対象) -> Option<公開パラメータの宣言欄> {
        let 宣言 = self.プレハブ.公開パラメータの宣言の表().values().find(|宣言| 宣言.対象 == 対象)?;
        Some(self.calc宣言欄(Some(対象), Some(宣言)))
    }

    fn calc宣言欄(&self, 対象: Option<公開パラメータの対象>, 宣言: Option<&公開パラメータの宣言>) -> 公開パラメータの宣言欄 {
        let 問題 = 宣言.and_then(|宣言| self.照らし合わせ?.find宣言の問題(宣言.識別子)).map(|問題| 問題.画面に出す文().to_owned());
        公開パラメータの宣言欄::new(self.ファイル, 対象, 宣言, 問題, self.目録)
    }

    fn calc対象の表示(&self, 対象: &公開パラメータの対象) -> String {
        let 識別子 = 対象.ゲームオブジェクト();
        let 物 = self
            .プレハブ
            .木()
            .findゲームオブジェクト(識別子)
            .map_or_else(|| format!("ゲームオブジェクト {}", 識別子.番号()), |物| format!("{} ({})", 物.名前().文字列(), 識別子.番号()));
        match 対象 {
            公開パラメータの対象::ゲームのコンポーネントの欄(_, コンポーネント, 欄) => {
                let 名前 = self
                    .目録
                    .and_then(|目録| 目録.findゲームのコンポーネントの記述(コンポーネント))
                    .map_or_else(|| コンポーネント.as文字列(), |記述| 記述.名前().as文字列());
                format!("{物} / {名前} / {}", 欄.as文字列())
            }
            公開パラメータの対象::差し込み口(_) => format!("{物} / 差し込み口"),
            公開パラメータの対象::内側の公開パラメータ(_, 宣言元, 内側の識別子) => {
                let 先 = find開いている参照先(self.管理, *宣言元);
                let 名前 = 先
                    .and_then(|先| 先.公開パラメータの宣言の表().get(内側の識別子))
                    .map_or_else(|| format!("公開パラメータ {}", 内側の識別子.番号()), |宣言| 宣言.名前.文字列().to_owned());
                format!("{物} / {名前}")
            }
        }
    }
}

pub(super) fn find開いている参照先(管理: &開いているファイルの管理, 参照先: アセットの識別子) -> Option<&プレハブ> {
    管理
        .開いているファイルlist()
        .iterファイル()
        .filter_map(|ファイル| ファイル.as型付きの開いている編集ファイル::<プレハブ>())
        .map(|開いている| 開いている.ファイル())
        .find(|プレハブ| プレハブ.アセットの識別子() == 参照先)
}
