use blitz_file::{ファイルの開き方, 絶対ファイルパス};

use crate::起動ごとのログのパスdef::起動ごとのログのパス;
use crate::{ログの1件, ログのwriteError};

const ファイルの上限バイト数: u64 = 4 * 1024 * 1024;

pub(crate) struct 起動ごとのログのファイル {
    通常: 絶対ファイルパス,
    書いたバイト数: u64,
    上限に達したか: bool,
}

impl 起動ごとのログのファイル {
    pub(crate) fn from確保済みのパス(パス: &起動ごとのログのパス) -> Self {
        Self {
            通常: パス.通常().clone(),
            書いたバイト数: 0,
            上限に達したか: false,
        }
    }

    pub(crate) fn try_write通常のファイル(&mut self, 行: &ログの1件, 上限の行: &ログの1件) -> Result<bool, ログのwriteError> {
        if self.上限に達したか {
            return Ok(false);
        }
        let 長さ = 行.try_バイト数()?;
        let 上限の行の長さ = 上限の行.try_バイト数()?;
        if self.書いたバイト数.saturating_add(長さ).saturating_add(上限の行の長さ) > ファイルの上限バイト数 {
            self.try_write追記する行(上限の行)?;
            self.上限に達したか = true;
            上限の行.print標準エラーへ写す行();
            return Ok(false);
        }
        self.try_write追記する行(行)?;
        Ok(true)
    }

    fn try_write追記する行(&mut self, 行: &ログの1件) -> Result<(), ログのwriteError> {
        let mut ファイル = ファイルの開き方::書き足す形.try_開く(&self.通常)?;
        // 一部だけ書いて失敗した場合も、次の試行で実際の容量を数える。
        self.書いたバイト数 = ファイル.metadata()?.len();
        let 結果 = 行.try_writeファイル(&mut ファイル);
        self.書いたバイト数 = ファイル.metadata()?.len();
        結果.map_err(Into::into)
    }
}
