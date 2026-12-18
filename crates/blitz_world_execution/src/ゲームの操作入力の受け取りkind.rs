//! @purpose @explain 世界実行が、ゲームの操作入力を受け取るかを表す選択肢。受け取る起動だけが、実刻みの有る描画で蓄積した入力を確定する。
//! 確定するかの判断は、この選択肢を読む側が持つ。

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ゲームの操作入力の受け取りKind {
    /// @explain ゲームを回す起動。実刻みの有る描画で入力を確定する。
    受け取る,
    /// @explain 遊ばない起動。入力の蓄積を確定せず、押し下げの旗を消費しない。
    受け取らない,
}

impl blitz_design::M不変Data for ゲームの操作入力の受け取りKind {}
