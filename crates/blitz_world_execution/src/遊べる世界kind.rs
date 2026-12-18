//! @explain @contract 再生の選択肢が、どの世界を遊べるかを表す選択肢。ゲームが選択肢ごとに宣言する。
//! 宣言の値を使って書き出すかを決めるのは、この選択肢を読む側である。

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 遊べる世界Kind {
    渡された地形の世界でも遊べる,
    /// @purpose @contract ゲームが決めた世界が要る。目的地などをゲームのコードが決めた座標に持つため、渡された世界では遊べない。
    ゲームが決めた世界が要る,
}

impl blitz_design::M不変Data for 遊べる世界Kind {}
