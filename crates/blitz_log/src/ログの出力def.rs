use crate::ログの保存先def::ログの保存先;
use crate::起動ごとのログのファイルdef::起動ごとのログのファイル;
use crate::{ログの1件, ログのwriteError, ログの起動Kind};

pub(crate) enum ログの出力 {
    起動の種類が未決,
    起動の種類が決定(ログの起動Kind),
    ファイルを作成済み(起動ごとのログのファイル),
}

impl ログの出力 {
    pub(crate) fn try_set起動の種類(&mut self, 種類: ログの起動Kind) -> Result<(), ログのwriteError> {
        match self {
            Self::起動の種類が未決 => {
                *self = Self::起動の種類が決定(種類);
                Ok(())
            }
            Self::起動の種類が決定(_) | Self::ファイルを作成済み(_) => Err(ログのwriteError::起動の種類を再設定した),
        }
    }

    pub(crate) fn try_write通常のファイル(&mut self, 保存先: &ログの保存先, 行: &ログの1件, 上限の行: &ログの1件) -> Result<bool, ログのwriteError> {
        let 種類 = match self {
            Self::起動の種類が未決 => None,
            Self::起動の種類が決定(種類) => Some(*種類),
            Self::ファイルを作成済み(ファイル) => return ファイル.try_write通常のファイル(行, 上限の行),
        };
        let パス = 保存先.try_ファイルのパスを確保する(種類)?;
        let mut ファイル = 起動ごとのログのファイル::from確保済みのパス(パス);
        let 結果 = ファイル.try_write通常のファイル(行, 上限の行);
        *self = Self::ファイルを作成済み(ファイル);
        結果
    }
}
