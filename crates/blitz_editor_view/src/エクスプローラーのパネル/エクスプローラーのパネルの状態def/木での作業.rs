//! @explain @contract 作業のあいだだけ対象を固定する。名前の下書きは一行入力欄が持ち、別の保存先の選びを持たない。

use super::{エクスプローラーのパネルの求め, エクスプローラーのパネルの状態};
use blitz_editor_core::{プロジェクトの操作, プロジェクトの置き先, プロジェクトの項目, 入力した名前};

#[derive(Debug, Clone)]
pub(super) enum 行の作業 {
    名前を付ける(プロジェクトの項目),
    消すか確かめる(プロジェクトの項目),
}

impl エクスプローラーのパネルの状態 {
    /// @explain 作成後の取り直しで親を開き、行を選び、そこで名前を入力する。
    pub fn 作った行で名前を付ける(&mut self, 表記: String) {
        self.示すか入力する(表記, true);
    }

    pub(super) fn 項目を探す(&self, 表記: &str) -> Option<プロジェクトの項目> {
        let 中身 = self.中身.as_ref()?;
        if let Some(位置) = 中身.findフォルダー(表記) {
            return Some(プロジェクトの項目::フォルダー(位置.clone()));
        }
        Some(プロジェクトの項目::ファイル(中身.findファイル(表記)?.位置().clone()))
    }

    pub(super) fn 作業を始める(&mut self, 表記: String, 作業: fn(プロジェクトの項目) -> 行の作業) {
        self.作業 = self.項目を探す(&表記).map(作業);
        self.選んでいる表記 = Some(表記);
        self.入力.キーを受けるか = true;
    }

    pub(super) fn 名前を決める(&mut self, 名前: String) {
        if let Some(行の作業::名前を付ける(項目)) = self.作業.take()
            && !self.入力.取り消したか
        {
            self.操作を頼む(プロジェクトの操作::名前を変える(項目, 入力した名前::from入力(名前)));
        }
    }

    pub(super) fn 消すのを決める(&mut self) {
        if let Some(行の作業::消すか確かめる(項目)) = self.作業.take() {
            self.操作を頼む(プロジェクトの操作::確認して消す(項目));
        }
    }

    pub(super) fn フォルダーに落とす(&mut self, 表記: String, 置き先: プロジェクトの置き先) {
        if let Some(項目) = self.項目を探す(&表記) {
            self.操作を頼む(プロジェクトの操作::動かす(項目, 置き先));
        }
    }

    pub(super) fn フォルダーを作る(&mut self, 表記: String) {
        self.選んでいる表記 = (!表記.is_empty()).then_some(表記);
        self.操作を頼む(プロジェクトの操作::フォルダーを作る(self.場所().to置き先()));
    }

    fn 操作を頼む(&mut self, 操作: プロジェクトの操作) {
        self.求めlist.push(エクスプローラーのパネルの求め::項目を扱う(操作));
    }
}
