//! ホストが持つ配置の描き方を、数値を使わずに選ぶ。

/// 画面の中でゲームの板を重ねる位置。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ゲーム画面の板の配置 {
    /// 画面の中央。行も中央へ揃える。
    中央,
    /// 画面の左上。
    左上,
    /// 描く範囲の下の中央。
    下,
}

impl blitz_design::M不変Data for ゲーム画面の板の配置 {}
