use crate::ログの保存先def::ログの保存先;
use crate::ログの書き込み結果def::ログの書き込み結果;
use crate::起動ごとのログのファイルdef::起動ごとのログのファイル;
use crate::{ログの1件, ログのwriteError, ログの出力元, ログの起動Kind};

pub(crate) enum ログの出力状態 {
    起動の種類が未決,
    起動の種類が決定(ログの起動Kind),
    ファイルを作成済み { ファイル: 起動ごとのログのファイル, 古いログを削除済みか: bool },
}

impl ログの出力状態 {
    pub(crate) fn try_set起動の種類(&mut self, 種類: ログの起動Kind) -> Result<(), ログのwriteError> {
        match self {
            Self::起動の種類が未決 => {
                *self = Self::起動の種類が決定(種類);
                Ok(())
            }
            Self::起動の種類が決定(_) | Self::ファイルを作成済み { .. } => Err(ログのwriteError::起動の種類を再設定した),
        }
    }

    pub(crate) fn try_write通常のログ(&mut self, 保存先: &ログの保存先, ログの1件: &ログの1件, 出力元: &ログの出力元) -> Result<ログの書き込み結果, ログのwriteError> {
        let 種類 = match self {
            Self::起動の種類が未決 => ログの起動Kind::起動の失敗,
            Self::起動の種類が決定(種類) => *種類,
            Self::ファイルを作成済み { ファイル, .. } => return ファイル.try_write通常のログ(ログの1件),
        };
        let パス = 保存先.try_ファイルのパスを確保する(種類, 出力元)?;
        let mut ファイル = 起動ごとのログのファイル::try_from確保済みのパス(パス, 出力元)?;
        let 結果 = ファイル.try_write通常のログ(ログの1件);
        *self = Self::ファイルを作成済み {
            ファイル, 古いログを削除済みか: false
        };
        結果
    }

    pub(crate) fn take古いログの削除が必要か(&mut self) -> bool {
        match self {
            Self::ファイルを作成済み { 古いログを削除済みか, .. } => !std::mem::replace(古いログを削除済みか, true),
            Self::起動の種類が未決 | Self::起動の種類が決定(_) => false,
        }
    }
}
