use std::sync::OnceLock;
use std::time::SystemTime;

use blitz_file::ルートの生成Error;

use crate::起動ごとのログのパスdef::起動ごとのログのパス;
use crate::{エディターのログのパス, ログの1件, ログのwriteError, ログの起動Kind, 起動ごとのログ名};

pub(crate) struct ログの保存先 {
    パスを調べる: fn() -> Result<エディターのログのパス, ルートの生成Error>,
    確保済み: OnceLock<起動ごとのログのパス>,
    起動時刻: SystemTime,
    プロセス番号: u32,
}

impl ログの保存先 {
    pub(crate) fn new(起動時刻: SystemTime, プロセス番号: u32, パスを調べる: fn() -> Result<エディターのログのパス, ルートの生成Error>) -> Self {
        Self {
            パスを調べる,
            確保済み: OnceLock::new(),
            起動時刻,
            プロセス番号,
        }
    }

    pub(crate) fn try_ファイルのパスを確保する(&self, 種類: Option<ログの起動Kind>) -> Result<&起動ごとのログのパス, ログのwriteError> {
        loop {
            if let Some(パス) = self.確保済み.get() {
                return Ok(パス);
            }
            let パス = (self.パスを調べる)().map_err(ログのwriteError::保存先)?;
            let 名前 = 起動ごとのログ名::try_from起動(種類, self.起動時刻, self.プロセス番号)?;
            let 候補 = 起動ごとのログのパス::try_new(パス.エディター().ログ(), &名前)?;
            // 初回の通常出力とpanicが競合しても、先に公開されたパスの組を両方で使う。
            // get_or_initは初期化中のpanicで同じロックを待ちうるため使わない。
            if let Err(余分な予約) = self.確保済み.set(候補) {
                余分な予約.通常().try_消す()?;
            }
        }
    }

    pub(crate) fn try_write_panicのファイル(&self, 行: &ログの1件) -> Result<(), ログのwriteError> {
        self.try_ファイルのパスを確保する(None)?.try_write_panicのファイル(行)
    }

    // 通常の起動時だけ呼ぶ。panicの初回確保ではディレクトリの走査も削除もしない。
    pub(crate) fn 古いログを消す(&self, 時刻: SystemTime, 場所: &str) {
        let Some(自分) = self.確保済み.get() else {
            return;
        };
        自分.古いログを消す(時刻, 場所);
    }
}
