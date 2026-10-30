use blitz_file::{ファイルの開き方, 絶対ファイルパス};

use crate::{ログの1件, ログのwriteError, ログのディレクトリのパス, 起動ごとのログ名};

pub(crate) struct 起動ごとのログのパス {
    置き場: ログのディレクトリのパス,
    通常: 絶対ファイルパス,
    panic用: 絶対ファイルパス,
}

impl 起動ごとのログのパス {
    pub(crate) fn try_new(置き場: &ログのディレクトリのパス, 名前: &起動ごとのログ名) -> Result<Self, ログのwriteError> {
        置き場.このディレクトリ().try_ディレクトリを作る()?;
        for 連番 in 1..=起動ごとのログ名::衝突を避ける連番の上限 {
            let 名前 = 名前.with連番(連番);
            let 通常 = 置き場.通常(&名前)?;
            let panic用 = 置き場.panic用(&名前)?;
            if panic用.在るか() {
                continue;
            }
            match ファイルの開き方::無いときだけ作る形.try_開く(&通常) {
                Ok(_) => {
                    return Ok(Self {
                        置き場: 置き場.clone(), 通常, panic用
                    });
                }
                Err(理由) if 理由.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(理由) => return Err(理由.into()),
            }
        }
        Err(ログのwriteError::名前の連番を使い切った)
    }

    pub(crate) fn 通常(&self) -> &絶対ファイルパス {
        &self.通常
    }

    pub(crate) fn 古いログを消す(&self, 時刻: std::time::SystemTime, 場所: &str) {
        self.置き場.古いログを消す(&self.通常, 時刻, 場所);
    }

    pub(crate) fn try_write_panicのファイル(&self, 行: &ログの1件) -> Result<(), ログのwriteError> {
        let mut ファイル = ファイルの開き方::書き足す形.try_開く(&self.panic用)?;
        行.try_write_panicのファイル(&mut ファイル)?;
        Ok(())
    }
}
