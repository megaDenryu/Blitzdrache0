//! 呼び出しの結末: 新しい会話で Gemini を1回呼んだ結果。スクリプトの出力と、その呼び出しが作った会話の識別子(特定できたとき)を持つ。
//!
//! 会話の識別子が無いのは、フィルタに止められるなどして会話が作られなかったとき、または会話の置き場を読めなかったときである。

use super::geminiの出力def::Geminiの出力;
use super::会話のiddef::会話のid;

/// 新しい会話での1回の呼び出しの結末。
pub(crate) struct 呼び出しの結末 {
    出力: Geminiの出力,
    会話: Option<会話のid>,
}

impl 呼び出しの結末 {
    /// スクリプトの出力と、特定できた会話を持つ。
    pub(crate) fn new(出力: Geminiの出力, 会話: Option<会話のid>) -> Self {
        Self { 出力, 会話 }
    }

    /// スクリプトの出力。
    pub(crate) fn 出力(&self) -> &Geminiの出力 {
        &self.出力
    }

    /// この呼び出しが作った会話。特定できなければ無し。
    pub(crate) fn 会話(&self) -> Option<&会話のid> {
        self.会話.as_ref()
    }

    /// スクリプトの出力を取り出す。
    pub(crate) fn into出力(self) -> Geminiの出力 {
        self.出力
    }
}
