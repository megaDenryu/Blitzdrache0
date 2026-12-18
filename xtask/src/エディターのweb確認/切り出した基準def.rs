//! @explain 切り出した基準: 応答の本文から切り出した基準(`{"起動の印":…,"識別子":…,"版":…}`)の一まとまり。JSON を読み書きする専用の道具を使わず、そのまま次の要求へ載せる。
//!
//! 中身を読むのは、編集ファイルの取得の経路に識別子を書くときだけである。どの筋書きも、この型で基準を受け渡す。

use std::fmt;

use super::手書きのhttpの送り手def::受け取った応答;
use super::確認の失敗def::確認の失敗;

/// @explain 切り出した基準とは、応答の本文から最初の閉じ括弧まで切り出した、基準の JSON の一まとまりのことである。
pub(super) struct 切り出した基準(String);

impl 切り出した基準 {
    /// @contract @explain 応答の本文から、基準の一まとまり(`{"起動の印":…}`)を最初の閉じ括弧まで切り出す。起動の印は16進の文字列であり、括弧を含まない。
    pub(super) fn try_from応答(応答: &受け取った応答) -> Result<Self, 確認の失敗> {
        let 本文 = 応答.本文();
        let 始まり = 本文.find(r#"{"起動の印""#);
        let 切り出した = 始まり.and_then(|位置| 本文[位置..].find('}').map(|終わり| &本文[位置..=位置 + 終わり]));
        切り出した.map(|断片| Self(断片.to_string())).ok_or_else(|| 確認の失敗::応答が想定と違う(format!("本文に基準が無い: {本文}")))
    }

    pub(super) fn try_識別子の番号(&self) -> Result<u64, 確認の失敗> {
        let 番号 = self.0.split_once(r#""識別子":"#).map(|(_, 後)| 後.chars().take_while(char::is_ascii_digit).collect::<String>());
        番号.and_then(|表記| 表記.parse::<u64>().ok()).ok_or_else(|| 確認の失敗::応答が想定と違う(format!("基準に識別子の番号が無い: {}", self.0)))
    }
}

impl fmt::Display for 切り出した基準 {
    fn fmt(&self, 書き先: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(書き先, "{}", self.0)
    }
}
