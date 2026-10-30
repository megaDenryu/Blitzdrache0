use std::io::Write;

use blitz_file::{ファイルの開き方, 絶対ファイルパス};

use crate::ログの行::{formatログの行, 標準エラーへコピーする};
use crate::起動ごとのログ名def::起動ごとのログ名;
use crate::{ログのディレクトリのパス, ログの書き込みError, ログの重さ};

const ファイルの上限バイト数: u64 = 4 * 1024 * 1024;

pub(crate) struct 起動ごとのログファイル {
    通常: 絶対ファイルパス,
    panic用: 絶対ファイルパス,
    書いたバイト数: u64,
    上限に達したか: bool,
}

impl 起動ごとのログファイル {
    pub(crate) fn try_new(置き場: &ログのディレクトリのパス, 名前: &起動ごとのログ名) -> Result<Self, ログの書き込みError> {
        置き場.このディレクトリ().try_ディレクトリを作る()?;
        for 連番 in 1..=1000 {
            let 名前 = 名前.with連番(連番);
            let 通常 = 置き場.通常(&名前)?;
            let panic用 = 置き場.panic用(&名前)?;
            if panic用.在るか() {
                continue;
            }
            match ファイルの開き方::無いときだけ作る形.try_開く(&通常) {
                Ok(_) => {
                    return Ok(Self {
                        通常,
                        panic用,
                        書いたバイト数: 0,
                        上限に達したか: false,
                    });
                }
                Err(理由) if 理由.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(理由) => return Err(理由.into()),
            }
        }
        Err(ログの書き込みError::名前の連番を使い切った)
    }

    pub(crate) fn 通常のパス(&self) -> &絶対ファイルパス {
        &self.通常
    }

    pub(crate) fn panic用のパス(&self) -> &絶対ファイルパス {
        &self.panic用
    }

    pub(crate) fn try_行を書く(&mut self, 行: &str) -> Result<bool, ログの書き込みError> {
        if self.上限に達したか {
            return Ok(false);
        }
        let 上限の行 = formatログの行(ログの重さ::警告, "blitz_log", format_args!("上限に達したため、以後は書かない"));
        let 長さ = u64::try_from(行.len()).map_err(std::io::Error::other)?;
        let 上限の行の長さ = u64::try_from(上限の行.len()).map_err(std::io::Error::other)?;
        if self.書いたバイト数.saturating_add(長さ).saturating_add(上限の行の長さ) > ファイルの上限バイト数 {
            self.try_追記する(&上限の行)?;
            self.上限に達したか = true;
            標準エラーへコピーする(&上限の行);
            return Ok(false);
        }
        self.try_追記する(行)?;
        Ok(true)
    }

    fn try_追記する(&mut self, 行: &str) -> Result<(), ログの書き込みError> {
        let mut ファイル = ファイルの開き方::書き足す形.try_開く(&self.通常)?;
        // write_allが一部だけ書いて失敗した場合も、次の試行で実際の容量を数える。
        self.書いたバイト数 = ファイル.metadata()?.len();
        let 結果 = ファイル.write_all(行.as_bytes()).and_then(|()| ファイル.flush());
        self.書いたバイト数 = ファイル.metadata()?.len();
        結果.map_err(Into::into)
    }
}
