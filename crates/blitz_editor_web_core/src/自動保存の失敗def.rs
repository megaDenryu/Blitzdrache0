//! 自動保存のファイルを書けなかった・消せなかった・戻せなかったことの、Web の編集ファイルの保存先と理由。
//!
//! 失敗しても編集は止めず、要求の受け手は失敗を結果に載せて返す。層6が、要求の処理での失敗はウィンドウのある起動なら帯へ、画面なしの起動なら標準エラーへ出し、復旧の失敗は標準エラーへ出す。

use std::fmt::Display;

use blitz_design::{MValueObject, M不変Data};

use crate::置き場からの相対パスの表記;
use crate::自動保存の操作def::自動保存の操作;

/// 自動保存の失敗とは、Web の編集ファイル1つの自動保存のファイルを、書けなかったか消せなかったか戻せなかったことの、編集ファイルの保存先と理由の組のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 自動保存の失敗 {
    保存先: 置き場からの相対パスの表記,
    操作: 自動保存の操作,
    説明: String,
}

impl M不変Data for 自動保存の失敗 {}
impl MValueObject for 自動保存の失敗 {}

impl 自動保存の失敗 {
    pub(crate) fn 書けなかった(保存先: 置き場からの相対パスの表記, 理由: impl Display) -> Self {
        Self::new(保存先, 自動保存の操作::書く, 理由)
    }

    pub(crate) fn 消せなかった(保存先: 置き場からの相対パスの表記, 理由: impl Display) -> Self {
        Self::new(保存先, 自動保存の操作::消す, 理由)
    }

    pub(crate) fn 戻せなかった(保存先: 置き場からの相対パスの表記, 理由: impl Display) -> Self {
        Self::new(保存先, 自動保存の操作::戻す, 理由)
    }

    fn new(保存先: 置き場からの相対パスの表記, 操作: 自動保存の操作, 理由: impl Display) -> Self {
        Self { 保存先, 操作, 説明: 理由.to_string() }
    }

    /// 自動保存のファイルの元の編集ファイルの、置き場からの相対パス。
    pub fn 保存先(&self) -> &置き場からの相対パスの表記 {
        &self.保存先
    }

    /// 何ができなかったかを言う文。理由は含まない。
    pub fn できなかったこと(&self) -> String {
        format!("Web の編集ファイル {} の自動保存のファイルを{}", self.保存先, self.操作.できなかった文())
    }

    /// できなかった理由の文。
    pub fn 説明(&self) -> &str {
        &self.説明
    }
}
