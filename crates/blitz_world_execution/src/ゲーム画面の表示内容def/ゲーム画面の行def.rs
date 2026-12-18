//! @contract 文字の内容と役割だけを宣言し、大きさ・色・空きの量はホストで決める。

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ゲーム画面の行 {
    見出し(String),
    案内(String),
    進行の表示(String),
    見出しの後の空き,
    まとまりの間の空き,
    台詞の話者(String),
    台詞の文(String),
    /// @explain 会話の板の、次へ進む・閉じる操作の案内と、会話の中の位置。
    台詞の送り(String),
}

impl blitz_design::M不変Data for ゲーム画面の行 {}
