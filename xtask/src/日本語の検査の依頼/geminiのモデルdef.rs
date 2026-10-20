//! Geminiのモデル: Gemini を呼び出すスクリプトへ渡すモデルの名前。起動引数で省けば、観点外のキモイ日本語チェック員の定義が決めた `gemini-3.8-flash-high` になる。
//!
//! モデルの名前の正しさは確かめない。使えるモデルの一覧は agy(`agy models`)が持ち、このリポジトリはそのコピーを持たないためである。名前が誤っていれば、スクリプトの出力にそのことが出る。

use std::fmt;

/// 省いたときに使うモデル。
pub(crate) const 既定のモデル: &str = "gemini-3.8-flash-high";

/// Gemini のモデルの名前(`agy models` の一覧の左の列の名前)。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Geminiのモデル(String);

impl Geminiのモデル {
    /// 起動引数に書かれた名前を持つ。
    pub(crate) fn new(名前: String) -> Self {
        Self(名前)
    }
}

impl Default for Geminiのモデル {
    fn default() -> Self {
        Self(既定のモデル.to_string())
    }
}

impl fmt::Display for Geminiのモデル {
    fn fmt(&self, 書き先: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(書き先, "{}", self.0)
    }
}
