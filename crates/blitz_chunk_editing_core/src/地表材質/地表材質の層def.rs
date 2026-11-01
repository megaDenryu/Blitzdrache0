//! 地表材質の層。並びは層0が草・層1が泥・層2が岩・層3が砂で固定し、重みの4バイトの並び・保存の形の並び・ゲームの焼きの並びと同じである。
//! 参照: `_doc/計画/ユビキタス言語/資産ストリーミング/データ/確定した語.md`「地表材質の層」。

use blitz_design::{MValueObject, M不変Data};

/// 地表材質の層とは、地表の塗り分けの成分1つのことであり、草・泥・岩・砂のどれかである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 地表材質の層 {
    /// 層0。新しいファイルの地表はすべてこの層である。
    草,
    /// 層1。
    泥,
    /// 層2。急勾配の岩肌ベイクが寄せる層である。
    岩,
    /// 層3。
    砂,
}

impl M不変Data for 地表材質の層 {}
impl MValueObject for 地表材質の層 {}

impl 地表材質の層 {
    /// 4つの層を層の番号の順に並べたもの。
    pub const 層の番号の順: [Self; 4] = [Self::草, Self::泥, Self::岩, Self::砂];

    /// 再生への書き出しで、この層に割り当てるエンジン材質名。材料のソースの `surface_layer_textures` の名前と対応する。
    pub const fn エンジン材質名(&self) -> &'static str {
        match self {
            Self::草 => "grass_a",
            Self::泥 => "dirt_a",
            Self::岩 => "rock_a",
            Self::砂 => "sand_a",
        }
    }

    // 重みの4つの並びの中で、この層の重みが置かれる位置。
    pub(crate) fn 並びの中の位置(&self) -> usize {
        match self {
            Self::草 => 0,
            Self::泥 => 1,
            Self::岩 => 2,
            Self::砂 => 3,
        }
    }
}
