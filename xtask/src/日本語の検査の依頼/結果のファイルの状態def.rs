//! 結果のファイルの状態: Gemini の呼び出しの後で、結果のファイルが在るか、在るなら判定結果の型として読めたか。やり直す理由を決めるために、呼び出しのたびに読み直す。

use blitz_file::絶対ファイルパス;

use super::ファイルの原文def::ファイルの原文;
use super::依頼の失敗def::日本語の検査の依頼Error;
use super::判定結果def::Geminiの判定結果;
use super::判定結果のparse_errordef::判定結果のparseError;

/// 呼び出しの後の結果のファイル。
pub(crate) enum 結果のファイルの状態 {
    無い,
    形に合わない(判定結果のparseError),
    読める(Geminiの判定結果),
}

impl 結果のファイルの状態 {
    /// 結果のファイルを読み、判定結果の型として読めるかを確かめる。ファイルが無いのは失敗でなく状態である。
    pub(crate) fn try_読む(ファイル: &絶対ファイルパス) -> Result<Self, 日本語の検査の依頼Error> {
        if !ファイル.在るか() {
            return Ok(Self::無い);
        }
        let 原文 = ファイルの原文::try_読む(ファイル)?;
        Ok(match Geminiの判定結果::try_parse結果の本文(原文.本文()) {
            Ok(判定結果) => Self::読める(判定結果),
            Err(理由) => Self::形に合わない(理由),
        })
    }

    /// 読めた判定結果。読めていなければ、結果のファイルがどうだったかを失敗として返す。
    pub(crate) fn try_判定結果を取り出す(self, ファイル: &絶対ファイルパス) -> Result<Geminiの判定結果, 日本語の検査の依頼Error> {
        match self {
            Self::読める(判定結果) => Ok(判定結果),
            Self::形に合わない(理由) => Err(日本語の検査の依頼Error::判定結果を読めない { パス: ファイル.to_string(), 理由 }),
            Self::無い => Err(日本語の検査の依頼Error::結果のファイルが書かれていない { パス: ファイル.to_string() }),
        }
    }
}
