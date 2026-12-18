//! @see @contract @purpose @explain 升目を2つに割る三角形のどちらか。対角は升目の左手前の格子点から右奥の格子点へ張る一本であり、
//! これは地形メッシュを組み立てる工程が固定した張り方と同じ規約である。両者が同じ規約に従うことが、
//! 見えている地形と物理の地形が一致することの根拠である。
//! 参照: `crates/blitz_terrain_bake/src/terrain/surface.rs`

/// @explain 升目を2つに割る三角形のどちらか。対角は升目の左手前の格子点から右奥の格子点へ張る一本である。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 升目の三角形 {
    /// @explain 手前左・奥左・奥右を頂点に持つ側。
    奥側,
    /// @explain 手前左・手前右・奥右を頂点に持つ側。
    手前側,
}
