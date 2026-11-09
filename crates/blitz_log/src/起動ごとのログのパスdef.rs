use blitz_file::{ファイルの開き方, 絶対ファイルパス};

use crate::{ログの1件, ログのwriteError, ログのディレクトリのパス, 起動ごとのログ名};

pub(crate) struct 起動ごとのログのパス {
    保存先: ログのディレクトリのパス,
    通常: 絶対ファイルパス,
    panic用: 絶対ファイルパス,
}

impl 起動ごとのログのパス {
    pub(crate) fn try_new(保存先: &ログのディレクトリのパス, 名前: &起動ごとのログ名) -> Result<Self, ログのwriteError> {
        保存先.このディレクトリ().try_ディレクトリを作る()?;
        for 連番 in 1..=起動ごとのログ名::衝突を避ける連番の上限 {
            let 名前 = 名前.with連番(連番);
            let 通常 = 保存先.通常(&名前)?;
            let panic用 = 保存先.panic用(&名前)?;
            if panic用.在るか() {
                continue;
            }
            match ファイルの開き方::無いときだけ作る形.try_開く(&通常) {
                Ok(_) => {
                    return Ok(Self {
                        保存先: 保存先.clone(), 通常, panic用
                    });
                }
                Err(理由) if 理由.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(理由) => return Err(理由.into()),
            }
        }
        Err(ログのwriteError::名前の連番を使い切った)
    }

    pub(crate) fn 通常のパス(&self) -> &絶対ファイルパス {
        &self.通常
    }

    pub(crate) fn 保存先(&self) -> &ログのディレクトリのパス {
        &self.保存先
    }

    pub(crate) fn try_write_panicのファイル(&self, ログの1件: &ログの1件) -> Result<(), ログのwriteError> {
        let mut ファイル = ファイルの開き方::書き足す形.try_開く(&self.panic用)?;
        ログの1件.try_write_panicのファイル(&mut ファイル)?;
        Ok(())
    }
}
