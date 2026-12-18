use super::ランチャーのイベントループの届け先def::ランチャーのイベントループの届け先;
use super::ランチャーの操作error::ランチャーの操作Error;
use super::ランチャーの登録行list::ランチャーの登録行List;
use super::ランチャーの行を開く::{self, ランチャーの行を開くResult};
use super::ランチャーへの登録::{self, ランチャーへの登録Kind};
use super::一覧を保存した後の知らせ;
use super::複製の識別子を振り直す;
use crate::エディターの連絡先def::エディターへの前に出す頼みの送信error::エディターへの前に出す頼みの送信Error;
use crate::ブリッツランチャーのプロジェクトの一覧def::{ブリッツランチャーのプロジェクトの一覧, 一覧のreadError, 一覧の変更Command};
use blitz_editor_core::エディターの利用者ごとの設定のパス;
use blitz_editor_view::お知らせの文;
use blitz_editor_view::ファイルの選び方;
use blitz_editor_view::ブリッツランチャーの画面def::{ブリッツランチャーの画面, ランチャーCommand, ランチャーの一覧の読み込みの結果, ランチャーの知らせ};
use blitz_editor_view::画面の文;
use std::sync::Arc;

pub(super) struct ランチャーのプロジェクト管理 {
    一覧: ブリッツランチャーのプロジェクトの一覧,
    行list: ランチャーの登録行List,
    一覧の読み込み: ランチャーの一覧の読み込みの結果,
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
            一覧の読み込み: 理由.map_or(ランチャーの一覧の読み込みの結果::読めた, |理由| 一覧を読めなかった結果(&理由)),
            知らせ: None,
            選び方,
            届け先,
        }
    }
    pub(super) fn 画面(&self) -> ブリッツランチャーの画面<'_> {
        ブリッツランチャーの画面::from表示(self.行list.表示行list(), &self.一覧の読み込み, self.知らせ.as_ref())
    }
    /// @explain ウインドウが前に出たときに、一覧のファイルを読み直し、フォルダーの有無と目印とエディターで開いているかを調べ直して行を作り直す。読み直せなかったときは、画面の一覧を前に読めたもののままにして、読めなかった理由を一覧の読み込みの結果へ残す。読み直せたときは、一覧を読めなかった結果を消す。操作の知らせには触れない。
    pub(super) fn readし直す(&mut self) {
        match self.一覧.try_readし直す() {
            Ok(()) => {
                self.一覧の読み込み = ランチャーの一覧の読み込みの結果::読めた;
                self.行を作り直す();
            }
            Err(理由) => self.一覧の読み込み = 一覧を読めなかった結果(&理由),
        }
    }
    /// @explain 知らせの行へ置く知らせを1か所で受ける。画面には起きたことと理由だけが出るので、失敗のときは詳しい内容をログへ書く。
    fn 知らせを置く(&mut self, 知らせ: ランチャーの知らせ) {
        if 知らせ.失敗か() {
            log::warn!("[blitz_launcher] {}", 知らせ.ログの1行());
        }
        self.知らせ = Some(知らせ);
    }
    fn 行を作り直す(&mut self) {
        self.行list = ランチャーの登録行List::from一覧(&self.一覧);
    }
    /// @explain 開いている行のエディターへ別のスレッドで出した前に出す頼みが終わったとき、前に出せなかったなら知らせの行に出す。
    pub(super) fn on開いているエディターを前に出す頼みが終わった(&mut self, 結果: Result<(), エディターへの前に出す頼みの送信Error>) {
        if let Some(知らせ) = ランチャーの行を開く::前に出せなかった知らせを作る(結果) {
            self.知らせを置く(知らせ);
        }
    }

    pub(super) fn apply操作list(&mut self, 操作list: Vec<ランチャーCommand>) {
        // @purpose 1回の描画の行番号が最後まで同じ対象のフォルダーを指すよう、全操作の後にだけ表示を作り直す。
        let mut 一覧を変えたか = false;
        for 操作 in 操作list {
            match self.try_apply操作(操作) {
                Ok(変えたか) => 一覧を変えたか |= 変えたか,
                Err(理由) => self.知らせを置く(理由.to知らせ()),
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
                let フォルダー = self.行list.try_開ける対象のフォルダー(番号)?.clone();
                match ランチャーの行を開く::try_開く(&フォルダー, &self.届け先)? {
                    ランチャーの行を開くResult::起動した => {
                        let 知らせ = self.try_変更を当てて保存する(一覧の変更Command::最後に開いた時刻を今にする(フォルダー))?;
                        self.知らせを置く(知らせ);
                        true
                    }
                    ランチャーの行を開くResult::前に出す頼みを出した => false,
                }
            }
            ランチャーCommand::一覧から外す(番号) => {
                let フォルダー = self.行list.try_対象のフォルダー(番号)?.clone();
                let 知らせ = self.try_変更を当てて保存する(一覧の変更Command::外す(フォルダー))?;
                self.知らせを置く(知らせ);
                true
            }
            ランチャーCommand::フォルダーを開く(番号) => {
                crate::osの既定のアプリで開く::try_開く(self.行list.try_対象のフォルダー(番号)?.外部の道具へ渡すパス()).map_err(ランチャーの操作Error::フォルダーを開けない)?;
                false
            }
        };
        Ok(一覧を変えたか)
    }
    /// @explain 選んだフォルダーを登録する。登録の前に一覧を読み直し、登録済みの別の行と識別子が重なる(複製した)フォルダーは、識別子を振り直す。振り直せなかったときは、登録しない。
    fn try_登録する(&mut self, 種類: ランチャーへの登録Kind) -> Result<bool, ランチャーの操作Error> {
        let Some(フォルダー) = ランチャーへの登録::try_登録するフォルダーを選ぶ(&self.選び方, 種類)? else {
            return Ok(false);
        };
        self.一覧.try_readし直す()?;
        let 振り直し = 複製の識別子を振り直す::try_振り直す(&フォルダー, &self.一覧)?;
        if let Some(知らせ) = 振り直し.to登録しなかった知らせ() {
            self.知らせを置く(知らせ);
            return Ok(false);
        }
        let 保存の知らせ = self.try_変更を当てて保存する(一覧の変更Command::登録する(フォルダー))?;
        self.知らせを置く(振り直し.to登録した後の知らせ(保存の知らせ));
        Ok(true)
    }
    /// @explain @purpose @contract 一覧のファイルを読み直してから変更を適用して書き、保存した結果の知らせを返す。ほかのランチャーが書いた登録を消さないためである。読み直せなかったときは、変更を適用せず、書かず、理由を返す。書き戻しの可否は読み直したときのものに従う。
    fn try_変更を当てて保存する(&mut self, 変更: 一覧の変更Command) -> Result<ランチャーの知らせ, ランチャーの操作Error> {
        self.一覧.try_readし直す()?;
        self.一覧.try_apply一覧の変更(変更)?;
        // @explain 保存できなくても、変更済みの一覧から表示を更新する。
        Ok(一覧を保存した後の知らせ::知らせを作る(self.一覧.try_write()))
    }
}

fn 一覧を読めなかった結果(理由: &一覧のreadError) -> ランチャーの一覧の読み込みの結果 {
    let 文 = お知らせの文::from起きたことと理由(画面の文::from定数("プロジェクトの一覧を読めませんでした。"), 理由);
    log::warn!("[blitz_launcher] {}", 文.ログの1行());
    ランチャーの一覧の読み込みの結果::読めなかった(文.画面の1行())
}
