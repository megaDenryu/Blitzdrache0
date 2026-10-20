//! 結果の本文の読み方: Gemini が書いた結果の本文を、どう読んで判定結果にできたか。JSON の欄ではなく、読んだ工程の結果である。

/// 結果の本文をどう読めたか。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum 結果の本文の読み方 {
    #[default]
    そのまま読めた,
    括弧の間を取り出して読めた,
}
