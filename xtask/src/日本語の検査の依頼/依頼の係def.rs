//! Geminiへの依頼の係: `cargo xtask gemini-japanese-check` の工程(Gemini に依頼する・やり直す・結果が判定結果の型として読めるかを見る)を順に進める係。読み書きするファイルを保持する。
//!
//! 結果のファイルは書き直さない。照らし合わせと候補置き場への追記は、別のコマンド(`照らし合わせの係def.rs`)が受け持つ。

use super::geminiの呼び出しdef::Geminiの呼び出し;
use super::ファイルの原文def::ファイルの原文;
use super::依頼の失敗def::日本語の検査の依頼Error;
use super::依頼の要約def::依頼の要約;
use super::依頼文def::依頼文;
use super::判定結果def::Geminiの判定結果;
use super::検査で読み書きするファイルdef::検査で読み書きするファイル;

/// 1回の依頼の係。読み書きするファイルを保持する。
pub(crate) struct Geminiへの依頼の係 {
    ファイル: 検査で読み書きするファイル,
}

impl Geminiへの依頼の係 {
    /// 読み書きするファイルを受け取る。
    pub(crate) fn new(ファイル: 検査で読み書きするファイル) -> Self {
        Self { ファイル }
    }

    /// Gemini に依頼し、結果のファイルが判定結果の型として読めることを確かめて、表示する要約を返す。
    pub(crate) fn try_依頼する(&self, 呼び出し: &Geminiの呼び出し) -> Result<依頼の要約, 日本語の検査の依頼Error> {
        let 結果 = self.ファイル.結果();
        結果.入っているディレクトリ().try_ディレクトリを作る().map_err(|誤り| 日本語の検査の依頼Error::ファイルに書けない { パス: 結果.to_string(), 誤り })?;
        let 経過 = 呼び出し.try_やり直しを1回まで許して依頼する(&依頼文::fromファイル(&self.ファイル), 結果)?;
        let 原文 = ファイルの原文::try_読む(結果)?;
        let 判定結果 = Geminiの判定結果::try_parse結果の本文(原文.本文()).map_err(|理由| 日本語の検査の依頼Error::判定結果を読めない { パス: 結果.to_string(), 理由 })?;
        Ok(依頼の要約::from依頼の結末(結果, &判定結果, &経過))
    }
}
