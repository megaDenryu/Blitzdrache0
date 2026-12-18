use blitz_file::{ファイルの開き方, 絶対ファイルパス};

use crate::ログの1件def::上限の通知の文;
use crate::ログの書き込み結果def::ログの書き込み結果;
use crate::起動ごとのログのパスdef::起動ごとのログのパス;
use crate::{ログの1件, ログのwriteError, ログの出力元, ログの重要度};

const ファイルの上限バイト数: u64 = 4 * 1024 * 1024;

pub(crate) struct 起動ごとのログのファイル {
    通常: 絶対ファイルパス,
    書いたバイト数: u64,
    上限の通知の予約バイト数: u64,
    出力元: ログの出力元,
    上限に達したか: bool,
}

impl 起動ごとのログのファイル {
    pub(crate) fn try_from確保済みのパス(パス: &起動ごとのログのパス, 出力元: &ログの出力元) -> Result<Self, ログのwriteError> {
        Ok(Self {
            通常: パス.通常のパス().clone(),
            書いたバイト数: 0,
            上限の通知の予約バイト数: ログの1件::try_calc上限の通知の予約バイト数(出力元)?,
            出力元: 出力元.clone(),
            上限に達したか: false,
        })
    }

    pub(crate) fn try_write通常のログ(&mut self, ログの1件: &ログの1件) -> Result<ログの書き込み結果, ログのwriteError> {
        if self.上限に達したか {
            return Ok(ログの書き込み結果::上限のため書かなかった);
        }
        let 長さ = ログの1件.try_calcバイト数()?;
        if self.書いたバイト数.saturating_add(長さ).saturating_add(self.上限の通知の予約バイト数) > ファイルの上限バイト数 {
            let 通知 = ログの1件::from内容(&self.出力元, ログの重要度::警告, format_args!("{上限の通知の文}"));
            self.try_write追記するログの1件(&通知)?;
            self.上限に達したか = true;
            return Ok(ログの書き込み結果::上限に達した(通知));
        }
        self.try_write追記するログの1件(ログの1件)?;
        Ok(ログの書き込み結果::書けた)
    }

    fn try_write追記するログの1件(&mut self, ログの1件: &ログの1件) -> Result<(), ログのwriteError> {
        let mut ファイル = ファイルの開き方::書き足す形.try_開く(&self.通常)?;
        self.書いたバイト数 = ファイル.metadata()?.len();
        if self.書いたバイト数.saturating_add(ログの1件.try_calcバイト数()?) > ファイルの上限バイト数 {
            return Err(std::io::Error::other("ログの追記でファイルの上限を超える").into());
        }
        let 結果 = ログの1件.try_writeファイル(&mut ファイル);
        // @purpose 一部だけ書いて失敗した場合も、次の試行で実際の容量を数える。
        self.書いたバイト数 = ファイル.metadata()?.len();
        結果.map_err(Into::into)
    }
}
