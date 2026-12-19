//! @explain エンジンのコミットの型。git の40桁の16進の小文字の表記だけを受け取る。

use blitz_design::{MValueObject, M不変Data};

/// @explain エンジンのコミットとは、エンジンのリポジトリの1つのコミットを指す、40桁の16進の小文字の表記のことである。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct エンジンのコミット(String);
impl M不変Data for エンジンのコミット {}
impl MValueObject for エンジンのコミット {}

#[derive(Debug, thiserror::Error)]
pub(crate) enum エンジンのコミットの生成Error {
    #[error("エンジンのコミットの表記が40桁の16進の小文字でない: {0}")]
    表記が違う(String),
}

const コミットの表記の桁数: usize = 40;

impl エンジンのコミット {
    /// @explain git が出した表記(前後の空白を除いたもの)から作る。
    pub(crate) fn try_from表記(表記: &str) -> Result<Self, エンジンのコミットの生成Error> {
        let 表記 = 表記.trim();
        let 形が合うか = 表記.len() == コミットの表記の桁数 && 表記.chars().all(|文字| 文字.is_ascii_digit() || ('a'..='f').contains(&文字));
        if 形が合うか { Ok(Self(表記.to_owned())) } else { Err(エンジンのコミットの生成Error::表記が違う(表記.to_owned())) }
    }
    /// @purpose git の引数とログへ渡す表記。画面には出さない(画面にはバージョンの番号を出す)。
    pub(crate) fn 表記(&self) -> &str {
        &self.0
    }
}
