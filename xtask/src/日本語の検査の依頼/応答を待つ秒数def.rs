//! 応答を待つ秒数: Gemini を呼び出すスクリプトが応答を待つ秒数。起動引数で省けば、観点外のキモイ日本語チェック員の定義が決めた600秒になる。

use std::fmt;
use std::num::NonZeroU32;

/// 省いたときに待つ秒数。
const 既定の秒数: NonZeroU32 = match NonZeroU32::new(600) {
    Some(秒数) => 秒数,
    None => panic!("既定の秒数の600が0になっている"),
};

/// Gemini の応答を待つ秒数。0秒は待たないことになり意味を成さないため持てない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct 応答を待つ秒数(NonZeroU32);

impl 応答を待つ秒数 {
    /// 10進の数字の表記を読む。数字でないか0なら無し。
    pub(crate) fn parse表記(表記: &str) -> Option<Self> {
        表記.trim().parse::<NonZeroU32>().ok().map(Self)
    }
}

impl Default for 応答を待つ秒数 {
    fn default() -> Self {
        Self(既定の秒数)
    }
}

impl fmt::Display for 応答を待つ秒数 {
    fn fmt(&self, 書き先: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(書き先, "{}", self.0)
    }
}
