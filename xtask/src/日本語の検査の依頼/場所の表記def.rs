//! 場所の表記: Gemini が `<ファイル>:<行>` の形で書いた場所を、ファイルの表記と行に分けた値。指摘の `場所` と `宣言の場所` の両方に使う。
//!
//! 最後のコロンの後ろが行番号として読めるときだけ行を持つ。読めなければ表記の全体をファイルの表記とし、行の無い場所として持つ。
//! 最後のコロンで分けるのは、Windows の絶対パス(`C:\…`)がドライブの後ろにもコロンを持つためである。

use std::fmt;

use super::ファイルの表記def::ファイルの表記;
use super::行番号def::行番号;

/// ファイルと行の組で書かれた場所。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct 場所の表記 {
    ファイル: ファイルの表記,
    行: Option<行番号>,
}

impl 場所の表記 {
    /// `<ファイル>:<行>` の形の表記を読む。行が読めなければ行の無い場所になる。
    pub(crate) fn parse表記(表記: &str) -> Self {
        match 表記.rsplit_once(':').and_then(|(ファイル, 行)| 行番号::parse表記(行).map(|行| (ファイル, 行))) {
            Some((ファイル, 行)) => Self {
                ファイル: ファイルの表記::new(ファイル.to_string()),
                行: Some(行),
            },
            None => Self {
                ファイル: ファイルの表記::new(表記.to_string()),
                行: None,
            },
        }
    }

    /// ファイルと行から作る。
    pub(crate) fn fromファイルと行(ファイル: ファイルの表記, 行: 行番号) -> Self {
        Self { ファイル, 行: Some(行) }
    }

    /// ファイルの部分。
    pub(crate) fn ファイル(&self) -> &ファイルの表記 {
        &self.ファイル
    }

    /// 行の部分。書かれていないか読めなければ無し。
    pub(crate) fn 行(&self) -> Option<行番号> {
        self.行
    }

    /// 行だけを置き換えた場所。
    #[must_use]
    pub(crate) fn with行(self, 行: 行番号) -> Self {
        Self {
            ファイル: self.ファイル, 行: Some(行)
        }
    }
}

impl fmt::Display for 場所の表記 {
    fn fmt(&self, 書き先: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.行 {
            Some(行) => write!(書き先, "{}:{行}", self.ファイル),
            None => write!(書き先, "{}", self.ファイル),
        }
    }
}
