//! Geminiの出力: Gemini を呼び出すスクリプトが標準出力と標準エラー出力へ出した文字列。呼び出しをやり直すべきかを判定する。
//!
//! やり直すのは観点外のキモイ日本語チェック員の定義の「Gemini の呼び方」が決めた3つのときだけである。1つは、出力が空か `timeout` を含み、結果のファイルも書かれていないとき。
//! 1つは、出力が「This request was blocked by Gemini's filters」で始まるとき。もう1つは、結果のファイルが在るのに判定結果の型として読めないとき。
//! 標準出力と標準エラー出力をこの順につないで1つの出力として見るのは、時間切れの知らせがどちらへ出るかをスクリプトが決めていないためである。

use std::process::Output;

use super::やり直しの理由def::やり直しの理由;
use super::結果のファイルの状態def::結果のファイルの状態;

const フィルタに止められたときの頭: &str = "This request was blocked by Gemini's filters";
const 時間切れの語: &str = "timeout";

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

    /// やり直すべきなら、その理由を判定する。結果のファイルの状態は、呼び出した後に読んだ値を受け取る。
    pub(crate) fn やり直しの理由を判定する(&self, 結果のファイル: &結果のファイルの状態) -> Option<やり直しの理由> {
        if self.0.trim_start().starts_with(フィルタに止められたときの頭) {
            return Some(やり直しの理由::フィルタに止められた);
        }
        match 結果のファイル {
            結果のファイルの状態::無い => (self.0.trim().is_empty() || self.0.contains(時間切れの語)).then_some(やり直しの理由::空の出力か時間切れで結果のファイルが無い),
            結果のファイルの状態::形に合わない(理由) => Some(やり直しの理由::結果のファイルが形に合わない {
                誤りの文: 理由.serdeの誤りの文().to_string()
            }),
            結果のファイルの状態::読める(_) => None,
        }
    }
}
