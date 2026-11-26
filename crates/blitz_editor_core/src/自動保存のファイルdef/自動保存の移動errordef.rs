//! 自動保存のファイルを移せなかった理由と、後始末にも失敗した場合はその理由を持つ。

use std::io;

use blitz_design::MResult;

use super::自動保存のファイル;
use crate::{プロジェクトフォルダーからの相対パス, 保存先, 保存先の入出力Error, 自動保存Error};

pub(super) struct 自動保存の移動Error<'a> {
    移す前の保存先: &'a 保存先,
    移動の失敗: io::Error,
    後始末の失敗: Option<後始末の失敗>,
}

enum 後始末の失敗 {
    削除(&'static str, io::Error),
    書き直し(保存先の入出力Error),
}

impl MResult for 自動保存の移動Error<'_> {}
impl MResult for 後始末の失敗 {}

impl<'a> 自動保存の移動Error<'a> {
    pub(super) fn from保存先と移動の失敗(移す前の保存先: &'a 保存先, 移動の失敗: io::Error) -> Self {
        Self {
            移す前の保存先,
            移動の失敗,
            後始末の失敗: None,
        }
    }

    // 元のファイルを消せる状態になってから呼ぶ。消せなかった場合は理由を保持する。
    pub(super) fn try_移す前のファイルを消す(&mut self, 説明: &'static str) -> bool {
        match 自動保存のファイル::try_ファイルを消す(self.移す前の保存先) {
            Ok(()) => true,
            Err(失敗) => {
                self.後始末の失敗 = Some(後始末の失敗::削除(説明, 失敗));
                false
            }
        }
    }

    pub(super) fn set書き直しの失敗(&mut self, 失敗: 保存先の入出力Error) {
        self.後始末の失敗 = Some(後始末の失敗::書き直し(失敗));
    }

    pub(super) fn into自動保存error(self, 相対パス: プロジェクトフォルダーからの相対パス) -> 自動保存Error {
        let 移動の失敗 = self.移動の失敗;
        let 理由 = match self.後始末の失敗 {
            None => 移動の失敗.to_string(),
            Some(後始末の失敗::削除(説明, 失敗)) => format!("{移動の失敗}。{説明}: {失敗}"),
            Some(後始末の失敗::書き直し(失敗)) => format!("{移動の失敗}。元の名前への書き直しにも失敗した: {失敗}"),
        };
        自動保存Error::from名前の変更失敗(相対パス, 理由)
    }
}
