//! ランチャーに登録したプロジェクトと、利用者ごとの設定への読み書き。

#[path = "ブリッツランチャーのプロジェクトの一覧def/最後に開いた時刻def.rs"]
mod 最後に開いた時刻def;
#[path = "ブリッツランチャーのプロジェクトの一覧def/登録したプロジェクトdef.rs"]
mod 登録したプロジェクトdef;
#[path = "ブリッツランチャーのプロジェクトの一覧def/登録したプロジェクトの行def.rs"]
mod 登録したプロジェクトの行def;
#[path = "ブリッツランチャーのプロジェクトの一覧def/一覧の保存の形def.rs"]
mod 一覧の保存の形def;
#[path = "ブリッツランチャーのプロジェクトの一覧def/一覧のファイルdef.rs"]
mod 一覧のファイルdef;
#[path = "ブリッツランチャーのプロジェクトの一覧def/一覧の読み書きの誤りdef.rs"]
mod 一覧の読み書きの誤りdef;

use blitz_editor_core::{エディターの利用者ごとの設定のパス, 絶対ディレクトリパス};
use 一覧のファイルdef::一覧のファイル;
use 登録したプロジェクトの行def::登録したプロジェクトの行;
pub(crate) use 一覧の読み書きの誤りdef::{一覧のreadError, 一覧のwriteError, 一覧の操作Error, 一覧を書いた結果};
pub(crate) use 最後に開いた時刻def::最後に開いた時刻;
pub(crate) use 登録したプロジェクトdef::登録したプロジェクト;

/// ブリッツランチャーのプロジェクトの一覧とは、登録行と、保存先と、書き戻しの可否の組のことである。
pub(crate) struct ブリッツランチャーのプロジェクトの一覧 {
    行: 登録したプロジェクトの行,
    ファイル: 一覧のファイル,
}

impl ブリッツランチャーのプロジェクトの一覧 {
    /// 読めなければ空の一覧と理由を返す。新しすぎる版で断ったファイルへは書き戻さない。
    pub(crate) fn read(保存先: エディターの利用者ごとの設定のパス) -> (Self, Option<一覧のreadError>) {
        let (ファイル, 行, 失敗) = 一覧のファイル::read(保存先);
        (Self { 行, ファイル }, 失敗)
    }

    pub(crate) fn try_write(&self) -> Result<一覧を書いた結果, 一覧のwriteError> {
        self.ファイル.try_write(&self.行)
    }

    /// 初めて登録する行の時刻を今にする。既存の行の時刻は変えない。
    pub(crate) fn try_追加する(&mut self, フォルダー: 絶対ディレクトリパス) -> Result<(), 一覧の操作Error> {
        let 時刻 = 最後に開いた時刻::try_今()?;
        Ok(self.行.try_追加する(登録したプロジェクト::new(フォルダー, 時刻))?)
    }

    pub(crate) fn try_外す(&mut self, フォルダー: &絶対ディレクトリパス) -> Result<(), 一覧の操作Error> {
        Ok(self.行.try_外す(フォルダー)?)
    }

    pub(crate) fn try_今開いた(&mut self, フォルダー: &絶対ディレクトリパス) -> Result<(), 一覧の操作Error> {
        self.行.try_今開いた(フォルダー)
    }

    pub(crate) fn 新しい順の行(&self) -> Vec<&登録したプロジェクト> {
        self.行.新しい順の行()
    }
}
