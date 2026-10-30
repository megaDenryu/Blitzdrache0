use std::sync::OnceLock;
use std::time::SystemTime;

use blitz_file::{ルートの生成Error, 絶対ファイルパス};

use crate::古いログの削除::古いログを消す;
use crate::起動ごとのログファイルdef::起動ごとのログファイル;
use crate::起動ごとのログ名def::起動ごとのログ名;
use crate::{エディターのログのパス, ログの書き込みError, ログの起動Kind};

pub(crate) struct ログの保存先 {
    パス: OnceLock<Result<エディターのログのパス, ルートの生成Error>>,
    panic用: OnceLock<絶対ファイルパス>,
    起動時刻: SystemTime,
    種類: OnceLock<ログの起動Kind>,
}

impl ログの保存先 {
    pub(crate) fn new() -> Self {
        Self {
            パス: OnceLock::new(),
            panic用: OnceLock::new(),
            起動時刻: SystemTime::now(),
            種類: OnceLock::new(),
        }
    }

    pub(crate) fn パスを渡す(&self, パス: Result<エディターのログのパス, ルートの生成Error>) {
        let _ = self.パス.set(パス);
    }

    pub(crate) fn 起動の種類を決める(&self, 種類: ログの起動Kind) {
        let _ = self.種類.set(種類);
    }

    pub(crate) fn try_通常のファイルを用意する(&self) -> Result<起動ごとのログファイル, ログの書き込みError> {
        let パス = self.パス.get().ok_or(ログの書き込みError::保存先が未設定)?.as_ref().map_err(|理由| ログの書き込みError::保存先(理由.clone()))?;
        let 置き場 = パス.エディター().ログ();
        // 引数を読む途中のpanicだけは種類をまだ決められないため、編集の名前で残す。
        let 種類 = self.種類.get().copied().unwrap_or(ログの起動Kind::編集);
        let 名前 = 起動ごとのログ名::try_from起動(種類, self.起動時刻)?;
        let ファイル = 起動ごとのログファイル::try_new(置き場, &名前)?;
        let _ = self.panic用.set(ファイル.panic用のパス().clone());
        古いログを消す(置き場, ファイル.通常のパス());
        Ok(ファイル)
    }

    pub(crate) fn try_panicの行を書く(&self, 行: &str) -> Result<(), ログの書き込みError> {
        let パス = match self.panic用.get() {
            Some(パス) => パス.clone(),
            // 最初のファイルを用意する途中のpanicでも、出力のロックを待たず別の名前を占有する。
            None => self.try_通常のファイルを用意する()?.panic用のパス().clone(),
        };
        パス.try_親のディレクトリを作って一時ファイル経由で書き込む(行.as_bytes())?;
        Ok(())
    }
}
