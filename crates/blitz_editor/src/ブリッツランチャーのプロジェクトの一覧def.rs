//! @explain ランチャーに登録したプロジェクトと、利用者ごとの設定への読み書き。

#[path = "ブリッツランチャーのプロジェクトの一覧def/一覧のerror.rs"]
mod 一覧のerror;
#[path = "ブリッツランチャーのプロジェクトの一覧def/一覧のファイルdef.rs"]
mod 一覧のファイルdef;
#[path = "ブリッツランチャーのプロジェクトの一覧def/一覧の保存の形def.rs"]
mod 一覧の保存の形def;
#[path = "ブリッツランチャーのプロジェクトの一覧def/一覧の変更command.rs"]
mod 一覧の変更command;
#[path = "ブリッツランチャーのプロジェクトの一覧def/最後に開いた時刻def.rs"]
mod 最後に開いた時刻def;
#[path = "ブリッツランチャーのプロジェクトの一覧def/登録したプロジェクトdef.rs"]
mod 登録したプロジェクトdef;
#[path = "ブリッツランチャーのプロジェクトの一覧def/登録したプロジェクトlist.rs"]
mod 登録したプロジェクトlist;

use blitz_editor_core::{エディターの利用者ごとの設定のパス, 書き戻した結果};
pub(crate) use 一覧のerror::{一覧のreadError, 一覧のwriteError, 一覧の操作Error};
use 一覧のファイルdef::一覧のファイル;
pub(crate) use 一覧の変更command::一覧の変更Command;
pub(crate) use 最後に開いた時刻def::最後に開いた時刻;
pub(crate) use 登録したプロジェクトdef::登録したプロジェクト;
use 登録したプロジェクトlist::登録したプロジェクトList;

/// @explain ブリッツランチャーのプロジェクトの一覧とは、登録行と、一覧を保存するファイル(読んだ結果で書き戻しの可否が決まる)の組のことである。
pub(crate) struct ブリッツランチャーのプロジェクトの一覧 {
    行list: 登録したプロジェクトList,
    ファイル: 一覧のファイル,
}

impl ブリッツランチャーのプロジェクトの一覧 {
    /// @explain @contract 読めなければ空の一覧と理由を返す。新しいバージョンで断ったファイルと、入出力に失敗して読めなかったファイルへは書き戻さない。
    pub(crate) fn read(保存先: エディターの利用者ごとの設定のパス) -> (Self, Option<一覧のreadError>) {
        let (ファイル, 行, 失敗) = 一覧のファイル::read(保存先);
        (Self { 行list: 行, ファイル }, 失敗)
    }

    /// @explain @purpose ファイルを読み直して、読めたときだけ、行と書き戻しの可否を読み直したときのものに替える。ほかのランチャーが書いた登録を取り込むためである。読めなかったときは、行も可否も替えずに理由を返す。
    pub(crate) fn try_readし直す(&mut self) -> Result<(), 一覧のreadError> {
        self.行list = self.ファイル.try_readし直す()?;
        Ok(())
    }

    pub(crate) fn try_apply一覧の変更(&mut self, 変更: 一覧の変更Command) -> Result<(), 一覧の操作Error> {
        変更.try_実行する(&mut self.行list)
    }

    pub(crate) fn try_write(&self) -> Result<書き戻した結果, 一覧のwriteError> {
        self.ファイル.try_write(&self.行list)
    }

    pub(crate) fn 新しい順の行(&self) -> Vec<&登録したプロジェクト> {
        self.行list.新しい順の行()
    }
}
