//! @contract @purpose 基準のラベル: 書き出した基準の表1つを名指す、コマンド行で渡す名前。表を書くファイルの名前がここから決まる。
//!
//! 使える文字をASCIIの英数字と下線と横線に限るのは、ラベルがそのままファイル名の一部になるためである。
//! 区切りや`..`を含む名前を受け取ると、表が所定フォルダーの外へ書かれる。変更の前のコミットのハッシュをラベルにする使い方を想定する。

use std::fmt;

use super::照合error::描画の出力の照合Error;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct 基準のラベル(String);

impl 基準のラベル {
    pub(crate) fn try_new(文字列: &str) -> Result<Self, 描画の出力の照合Error> {
        if 文字列.is_empty() {
            return Err(描画の出力の照合Error::ラベルが空である);
        }
        if let Some(文字) = 文字列.chars().find(|文字| !(文字.is_ascii_alphanumeric() || *文字 == '_' || *文字 == '-')) {
            return Err(描画の出力の照合Error::ラベルが使えない文字を含む { ラベル: 文字列.to_string(), 文字 });
        }
        Ok(Self(文字列.to_string()))
    }
}

impl fmt::Display for 基準のラベル {
    fn fmt(&self, 書き手: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(書き手, "{}", self.0)
    }
}
