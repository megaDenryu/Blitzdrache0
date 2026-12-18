use std::sync::OnceLock;
use std::time::SystemTime;

use blitz_file::ルートの生成Error;

use crate::起動ごとのログのパスdef::起動ごとのログのパス;
use crate::{エディターのログのパス, プロセス番号, ログの1件, ログのwriteError, ログの出力元, ログの起動Kind, 起動ごとのログ名};

pub(crate) struct ログの保存先 {
    パスを調べる: fn() -> Result<エディターのログのパス, ルートの生成Error>,
    確保済み: OnceLock<起動ごとのログのパス>,
    起動時刻: SystemTime,
    プロセス番号: プロセス番号,
}

impl ログの保存先 {
    pub(crate) fn new(起動時刻: SystemTime, プロセス番号: プロセス番号, パスを調べる: fn() -> Result<エディターのログのパス, ルートの生成Error>) -> Self {
        Self {
            パスを調べる,
            確保済み: OnceLock::new(),
            起動時刻,
            プロセス番号,
        }
    }

    pub(crate) fn try_ファイルのパスを確保する(&self, 種類: ログの起動Kind, 出力元: &ログの出力元) -> Result<&起動ごとのログのパス, ログのwriteError> {
        loop {
            if let Some(パス) = self.確保済み.get() {
                return Ok(パス);
            }
            let パス = (self.パスを調べる)().map_err(ログのwriteError::保存先)?;
            let 起動時刻 = 出力元.try_地域の時刻(self.起動時刻).map_err(ログのwriteError::時計)?;
            let 名前 = 起動ごとのログ名::from起動(種類, &起動時刻, self.プロセス番号);
            let 候補 = 起動ごとのログのパス::try_new(パス.エディター().ログ(), &名前)?;
            // @explain @rejected 初回の通常出力とpanicが競合しても、先に公開されたパスの組を両方で使う。
            // get_or_initは初期化中のpanicで同じロックを待ちうるため使わない。
            if let Err(余分な予約) = self.確保済み.set(候補) {
                余分な予約.通常のパス().try_消す()?;
            }
        }
    }

    pub(crate) fn try_write_panicのファイル(&self, ログの1件: &ログの1件, 出力元: &ログの出力元) -> Result<(), ログのwriteError> {
        self.try_ファイルのパスを確保する(ログの起動Kind::起動の失敗, 出力元)?.try_write_panicのファイル(ログの1件)
    }

    pub(crate) fn 確保済みのパス(&self) -> Option<&起動ごとのログのパス> {
        self.確保済み.get()
    }
}
