//! Geminiの出力: Gemini を呼び出すスクリプトが標準出力と標準エラー出力へ出した文字列。同じ依頼文でやり直すべきかを判定する。
//!
//! やり直すのは観点外のキモイ日本語チェック員の定義の「Gemini の呼び方」が決めた2つのときだけである。1つは、出力が空か `timeout` を含み、結果のファイルも書かれていないとき。
//! もう1つは、出力が「This request was blocked by Gemini's filters」で始まるとき。このフィルタは、同じ依頼文でもやり直すと通ることがある。
//! 標準出力と標準エラー出力をこの順につないで1つの出力として見るのは、時間切れの知らせがどちらへ出るかをスクリプトが決めていないためである。

use std::fmt;
use std::process::Output;

const フィルタに止められたときの頭: &str = "This request was blocked by Gemini's filters";
const 時間切れの語: &str = "timeout";

/// 同じ依頼文でやり直す理由。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum やり直しの理由 {
    空の出力か時間切れで結果のファイルが無い,
    フィルタに止められた,
}

/// スクリプトが出した文字列。
pub(crate) struct Geminiの出力(String);

impl Geminiの出力 {
    /// 終わったスクリプトの標準出力と標準エラー出力を、この順につなぐ。UTF-8 でないバイトは置換文字にする。
    pub(crate) fn from終わったプロセスの出力(出力: &Output) -> Self {
        Self(format!("{}{}", String::from_utf8_lossy(&出力.stdout), String::from_utf8_lossy(&出力.stderr)))
    }

    /// つないだ出力の全文。やり直しても駄目だったときに、そのまま表示する。
    pub(crate) fn 本文(&self) -> &str {
        &self.0
    }

    /// やり直すべきなら、その理由を判定する。結果のファイルが在るかは、呼び出した後に確かめた値を受け取る。
    pub(crate) fn やり直しの理由を判定する(&self, 結果のファイルが在るか: bool) -> Option<やり直しの理由> {
        if self.0.trim_start().starts_with(フィルタに止められたときの頭) {
            return Some(やり直しの理由::フィルタに止められた);
        }
        let 空か時間切れか = self.0.trim().is_empty() || self.0.contains(時間切れの語);
        (空か時間切れか && !結果のファイルが在るか).then_some(やり直しの理由::空の出力か時間切れで結果のファイルが無い)
    }
}

impl fmt::Display for やり直しの理由 {
    fn fmt(&self, 書き先: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::空の出力か時間切れで結果のファイルが無い => write!(書き先, "出力が空か timeout を含み、結果のファイルも書かれていなかった"),
            Self::フィルタに止められた => write!(書き先, "Gemini のフィルタに止められた"),
        }
    }
}
