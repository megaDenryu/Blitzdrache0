//! @explain GPU継ぎ目検査が指定する、隣接2チャンクと詳細段と欠落チャンクの設定。

use blitz_engine::チャンク座標;
use blitz_render::地形詳細段;

/// @explain GPU継ぎ目検査が指定する、隣接2チャンクとその詳細段と欠落チャンクの設定。
#[derive(Debug, Clone, Copy)]
pub struct 詳細段継ぎ目検査設定 {
    pub 一方座標: チャンク座標,
    pub 一方の詳細段: 地形詳細段,
    pub 他方座標: チャンク座標,
    pub 他方の詳細段: 地形詳細段,
    /// @explain 欠落させるチャンクの座標。欠落させないなら無し。
    pub 欠落座標: Option<チャンク座標>,
}
