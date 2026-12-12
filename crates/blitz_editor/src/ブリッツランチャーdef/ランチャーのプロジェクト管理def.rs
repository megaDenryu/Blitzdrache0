use super::ランチャーのイベントループの届け先def::ランチャーのイベントループの届け先;
use super::ランチャーの操作error::ランチャーの操作Error;
use super::ランチャーの登録行list::ランチャーの登録行List;
use super::ランチャーの行を開く::{self, ランチャーの行を開くResult};
use super::ランチャーへの登録::{self, ランチャーへの登録Kind};
use super::一覧を保存した後の知らせ;
use super::複製の識別子を振り直す;
use crate::エディターの連絡先def::エディターへの前に出す頼みの送信error::エディターへの前に出す頼みの送信Error;
use crate::ブリッツランチャーのプロジェクトの一覧def::{ブリッツランチャーのプロジェクトの一覧, 一覧の変更Command};
use blitz_editor_core::エディターの利用者ごとの設定のパス;
use blitz_editor_view::ファイルの選び方;
use blitz_editor_view::ブリッツランチャーの画面def::{ブリッツランチャーの画面, ランチャーCommand, ランチャーの知らせ};
use std::sync::Arc;

pub(super) struct ランチャーのプロジェクト管理 {
    一覧: ブリッツランチャーのプロジェクトの一覧,
    行list: ランチャーの登録行List,
    知らせ: Option<ランチャーの知らせ>,
    選び方: ファイルの選び方,
    届け先: Arc<ランチャーのイベントループの届け先>,
}
impl ランチャーのプロジェクト管理 {
    pub(super) fn read(保存先: エディターの利用者ごとの設定のパス, 選び方: ファイルの選び方, 届け先: Arc<ランチャーのイベントループの届け先>) -> Self {
        let (一覧, 理由) = ブリッツランチャーのプロジェクトの一覧::read(保存先);
        let 行 = ランチャーの登録行List::from一覧(&一覧);
        Self {
            一覧,
            行list: 行,
            知らせ: 理由.map(|理由| ランチャーの知らせ::from一覧を読めなかった(理由.to_string())),
            選び方,
            届け先,
        }
    }
    pub(super) fn 画面(&self) -> ブリッツランチャーの画面<'_> {
        ブリッツランチャーの画面::from表示(self.行list.表示行list(), self.知らせ.as_ref())
    }
    /// ウインドウが前に出たときに、一覧のファイルを読み直し、フォルダーと目印と開いているかを調べ直して行を作り直す。読み直せなかったときは、画面の一覧を前に読めたもののままにして、読めなかった理由を知らせる。起動のときに出した知らせと同じ理由なら、知らせを替えない。読み直せたときは、前に出した一覧を読めなかった知らせを消す。
    pub(super) fn readし直す(&mut self) {
        match self.一覧.try_readし直す() {
            Ok(()) => {
                if self.知らせ.as_ref().is_some_and(ランチャーの知らせ::一覧を読めなかったか) {
                    self.知らせ = None;
                }
                self.行を作り直す();
            }
            Err(理由) => {
                let 新しい知らせ = ランチャーの知らせ::from一覧を読めなかった(理由.to_string());
                if !self.知らせ.as_ref().is_some_and(|今の知らせ| 今の知らせ.同じ読み込みの失敗か(&新しい知らせ)) {
                    self.知らせ = Some(新しい知らせ);
                }
            }
        }
    }
    fn 行を作り直す(&mut self) {
        self.行list = ランチャーの登録行List::from一覧(&self.一覧);
    }
    /// 開いている行のエディターへ別のスレッドで出した前に出す頼みが終わったとき、前に出せなかったなら知らせの行に出す。
    pub(super) fn on開いているエディターを前に出す頼みが終わった(&mut self, 結果: Result<(), エディターへの前に出す頼みの送信Error>) {
        if let Some(知らせ) = ランチャーの行を開く::前に出せなかった知らせを作る(結果) {
            self.知らせ = Some(知らせ);
        }
    }

    pub(super) fn apply操作list(&mut self, 操作list: Vec<ランチャーCommand>) {
        // 1回の描画の行番号を最後まで同じ宛先へ向け、全操作の後にだけ表示を作り直す。
        let mut 一覧を変えたか = false;
        for 操作 in 操作list {
            match self.try_apply操作(操作) {
                Ok(変えたか) => 一覧を変えたか |= 変えたか,
                Err(理由) => self.知らせ = Some(ランチャーの知らせ::from操作の失敗(理由.to_string())),
            }
        }
        if 一覧を変えたか {
            self.行を作り直す();
        }
    }
    fn try_apply操作(&mut self, 操作: ランチャーCommand) -> Result<bool, ランチャーの操作Error> {
        let 一覧を変えたか = match 操作 {
            ランチャーCommand::新しく作る => self.try_登録する(ランチャーへの登録Kind::新しく作る)?,
            ランチャーCommand::既存のフォルダーを追加 => self.try_登録する(ランチャーへの登録Kind::既存のプロジェクトを追加する)?,
            ランチャーCommand::開く(番号) => {
                let フォルダー = self.行list.try_開ける宛先(番号)?.clone();
                match ランチャーの行を開く::try_開く(&フォルダー, &self.届け先)? {
                    ランチャーの行を開くResult::起動した => {
                        self.知らせ = Some(self.try_変更を当てて保存する(一覧の変更Command::最後に開いた時刻を今にする(フォルダー))?);
                        true
                    }
                    ランチャーの行を開くResult::前に出す頼みを出した => false,
                }
            }
            ランチャーCommand::一覧から外す(番号) => {
                let フォルダー = self.行list.try_宛先(番号)?.clone();
                self.知らせ = Some(self.try_変更を当てて保存する(一覧の変更Command::外す(フォルダー))?);
                true
            }
            ランチャーCommand::フォルダーを開く(番号) => {
                crate::osの既定のアプリで開く::try_開く(self.行list.try_宛先(番号)?.外部の道具へ渡すパス()).map_err(ランチャーの操作Error::フォルダーを開けない)?;
                false
            }
        };
        Ok(一覧を変えたか)
    }
    /// 選んだフォルダーを登録する。登録の前に一覧を読み直し、登録済みの別の行と識別子が重なる(複製した)フォルダーは、識別子を振り直す。振り直せなかったときは、登録しない。
    fn try_登録する(&mut self, 種類: ランチャーへの登録Kind) -> Result<bool, ランチャーの操作Error> {
        let Some(フォルダー) = ランチャーへの登録::try_登録するフォルダーを選ぶ(&self.選び方, 種類)? else {
            return Ok(false);
        };
        self.一覧.try_readし直す()?;
        let 振り直し = 複製の識別子を振り直す::try_振り直す(&フォルダー, &self.一覧)?;
        if let Some(知らせ) = 振り直し.to登録しなかった知らせ() {
            self.知らせ = Some(知らせ);
            return Ok(false);
        }
        let 保存の知らせ = self.try_変更を当てて保存する(一覧の変更Command::登録する(フォルダー))?;
        self.知らせ = Some(振り直し.to登録した後の知らせ(保存の知らせ));
        Ok(true)
    }
    /// 一覧のファイルを読み直してから変更を適用して書き、保存した結果の知らせを返す。ほかのランチャーが書いた登録を消さないためである。読み直せなかったときは、変更を適用しず、書かず、理由を返す。書き戻しの可否は読み直したときのものに従う。
    fn try_変更を当てて保存する(&mut self, 変更: 一覧の変更Command) -> Result<ランチャーの知らせ, ランチャーの操作Error> {
        self.一覧.try_readし直す()?;
        self.一覧.try_apply一覧の変更(変更)?;
        // 保存できなくても、変更済みの一覧から表示を更新する。
        Ok(一覧を保存した後の知らせ::知らせを作る(self.一覧.try_write()))
    }
}
