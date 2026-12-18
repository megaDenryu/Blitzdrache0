//! @purpose ホストが持つ配置の描き方を、数値を使わずに選ぶ。

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ゲーム画面の板の配置 {
    /// @explain 画面の中央。行も中央へ揃える。
    中央,
    左上,
    /// @explain 描く範囲の下の中央。
    下,
}

impl blitz_design::M不変Data for ゲーム画面の板の配置 {}
