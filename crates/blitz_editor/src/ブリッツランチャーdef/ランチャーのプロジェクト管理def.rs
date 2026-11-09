use std::ffi::OsStr;
use blitz_editor_core::エディターの利用者ごとの設定のパス;
use blitz_editor_view::ブリッツランチャーの画面def::{ブリッツランチャーの画面, ランチャーCommand, ランチャーの表示文};
use crate::ブリッツランチャーのプロジェクトの一覧def::{ブリッツランチャーのプロジェクトの一覧, 一覧を書いた結果};
use crate::起動の指定def::プロジェクトを指定する語;
use super::ランチャーの操作errordef::ランチャーの操作Error;
use super::ランチャーの登録行listdef::ランチャーの登録行List;
use super::ランチャーへの登録::{self, ランチャーへの登録Kind};

pub(super) struct ランチャーのプロジェクト管理 {
    一覧: ブリッツランチャーのプロジェクトの一覧,
    行: ランチャーの登録行List,
    知らせ: Option<ランチャーの表示文>,
}
impl ランチャーのプロジェクト管理 {
    pub(super) fn read(保存先: エディターの利用者ごとの設定のパス) -> Self {
        let (一覧, 理由) = ブリッツランチャーのプロジェクトの一覧::read(保存先);
        let 行 = ランチャーの登録行List::read(&一覧);
        Self { 一覧, 行, 知らせ: 理由.map(|理由| ランチャーの表示文::from文字列(理由.to_string())) }
    }
    pub(super) fn 画面(&self) -> ブリッツランチャーの画面<'_> {
        ブリッツランチャーの画面::from表示(self.行.表示行list(), self.知らせ.as_ref())
    }
    pub(super) fn 行を読み直す(&mut self) { self.行 = ランチャーの登録行List::read(&self.一覧); }

    pub(super) fn 操作を行う(&mut self, 操作list: Vec<ランチャーCommand>) {
        // 1回の描画の行番号を最後まで同じ宛先へ向け、全操作の後にだけ表示を作り直す。
        let mut 一覧を変えたか = false;
        for 操作 in 操作list {
            match self.try_操作を行う(操作) {
                Ok(変えたか) => 一覧を変えたか |= 変えたか,
                Err(理由) => self.知らせ = Some(ランチャーの表示文::from文字列(理由.to_string())),
            }
        }
        if 一覧を変えたか { self.行を読み直す(); }
    }
    fn try_操作を行う(&mut self, 操作: ランチャーCommand) -> Result<bool, ランチャーの操作Error> {
        let 一覧を変えたか = match 操作 {
            ランチャーCommand::新しく作る => self.try_登録する(ランチャーへの登録Kind::新しく作る)?,
            ランチャーCommand::既存のフォルダーを追加 => self.try_登録する(ランチャーへの登録Kind::既存を追加する)?,
            ランチャーCommand::開く(番号) => {
                let フォルダー = self.行.try_開ける宛先(番号)?;
                crate::自分の実行ファイルの起動def::try_引数を付けて起動する([OsStr::new(プロジェクトを指定する語), フォルダー.外部の道具へ渡すパス().as_os_str()])?;
                self.一覧.try_今開いた(フォルダー)?;
                true
            }
            ランチャーCommand::一覧から外す(番号) => { self.一覧.try_外す(self.行.try_宛先(番号)?)?; true }
            ランチャーCommand::フォルダーを開く(番号) => {
                crate::osの既定の画面で開く::try_開く(self.行.try_宛先(番号)?.外部の道具へ渡すパス()).map_err(ランチャーの操作Error::フォルダーを開けない)?;
                false
            }
        };
        if 一覧を変えたか {
            // 保存できなくても、変更済みの一覧から表示を更新する。
            self.知らせ = Some(ランチャーの表示文::from文字列(match self.一覧.try_write() {
                Ok(一覧を書いた結果::書いた) => "プロジェクトの一覧を保存しました".to_owned(),
                Ok(一覧を書いた結果::書き戻さなかった) => "一覧の版を読めないため、この起動では一覧へ書き戻しません".to_owned(),
                Err(理由) => ランチャーの操作Error::from(理由).to_string(),
            }));
        }
        Ok(一覧を変えたか)
    }
    fn try_登録する(&mut self, 種類: ランチャーへの登録Kind) -> Result<bool, ランチャーの操作Error> {
        let Some(フォルダー) = ランチャーへの登録::try_登録するフォルダーを選ぶ(種類)? else { return Ok(false) };
        self.一覧.try_追加する(フォルダー)?;
        Ok(true)
    }
}
