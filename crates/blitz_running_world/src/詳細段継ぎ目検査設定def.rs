//! GPU継ぎ目検査が指定する、隣接2チャンクと詳細段と欠落チャンクの設定。

use blitz_engine::チャンク座標;
use blitz_render::地形詳細段;

#[derive(Debug, Clone, Copy)]
pub struct 詳細段継ぎ目検査設定 {
    pub 一方座標: チャンク座標,
    pub 一方段: 地形詳細段,
    pub 他方座標: チャンク座標,
    pub 他方段: 地形詳細段,
    pub 欠落座標: Option<チャンク座標>,
}
