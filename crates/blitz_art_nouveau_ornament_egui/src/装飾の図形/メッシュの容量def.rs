//! @explain メッシュの容量。

use blitz_design::{MValueObject, M不変Data};
use egui::Mesh;

// @explain @purpose メッシュの容量とは、egui のメッシュへあらかじめ確保しておく、頂点の数と三角形の頂点番号の数のことである。前に作った装飾の図形から計算し、次に同じくらいの図形を作るときに、足しながら確保し直す計算コストを省く。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct メッシュの容量 {
    頂点の数: usize,
    頂点番号の数: usize,
}

impl M不変Data for メッシュの容量 {}
impl MValueObject for メッシュの容量 {}

impl メッシュの容量 {
    // @explain メッシュが持つ頂点と頂点番号の数を、そのまま容量にする。
    pub(super) fn fromメッシュ(メッシュ: &Mesh) -> Self {
        Self {
            頂点の数: メッシュ.vertices.len(),
            頂点番号の数: メッシュ.indices.len(),
        }
    }

    // @explain この容量をあらかじめ確保した、空のメッシュ。
    pub(super) fn into空のメッシュ(self) -> Mesh {
        Mesh {
            vertices: Vec::with_capacity(self.頂点の数),
            indices: Vec::with_capacity(self.頂点番号の数),
            ..Mesh::default()
        }
    }
}
