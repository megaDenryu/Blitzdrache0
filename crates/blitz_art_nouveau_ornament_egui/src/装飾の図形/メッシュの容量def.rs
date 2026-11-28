//! メッシュの容量。

use blitz_design::{MValueObject, M不変Data};
use egui::Mesh;

// メッシュの容量とは、egui のメッシュへ先に取っておく、頂点の数と三角形の頂点の番号の数のことである。前に作った装飾の図形から求め、次に同じくらいの図形を作るときに、足しながら取り直す費用を省く。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct メッシュの容量 {
    頂点の数: usize,
    番号の数: usize,
}

impl M不変Data for メッシュの容量 {}
impl MValueObject for メッシュの容量 {}

impl メッシュの容量 {
    // メッシュが持つ頂点と番号の数を、そのまま容量にする。
    pub(super) fn fromメッシュ(メッシュ: &Mesh) -> Self {
        Self {
            頂点の数: メッシュ.vertices.len(),
            番号の数: メッシュ.indices.len(),
        }
    }

    // この容量を先に取った、空のメッシュ。
    pub(super) fn to空のメッシュ(self) -> Mesh {
        Mesh {
            vertices: Vec::with_capacity(self.頂点の数),
            indices: Vec::with_capacity(self.番号の数),
            ..Mesh::default()
        }
    }
}
