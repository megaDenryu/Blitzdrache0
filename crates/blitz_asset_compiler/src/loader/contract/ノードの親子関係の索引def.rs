//! ノードの親子関係の索引。担当するのは、あるノードから根まで遡って単位行列でない変換を持つノードを集めることである。
//! それが何の破れであるかと読み手へ渡す文面は、静的シーンなら`node_scan`が、群の原型なら`archetype_node_scan`が持つ。
//!
//! 索引を型で持つのは、遡りごとに親の添字表を組み直さずに済ませるためと、閉路を持つ壊れた文書でも遡りが必ず止まることを
//! この型の中の1箇所で保証するためである。2つの契約が同じ遡りを使うため、写しを2つ持つと片方だけが直る。

use super::target::{名前を写す, 対象位置};

const 単位行列: [[f32; 4]; 4] = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];

pub(super) struct ノードの親子関係の索引 {
    親添字一覧: Vec<Option<usize>>, // 添字はノード番号、値はその親。根は`None`
}

impl ノードの親子関係の索引 {
    pub(super) fn from文書(文書: &gltf::Document) -> Self {
        let mut 親添字一覧 = vec![None; 文書.nodes().len()];
        for 親 in 文書.nodes() {
            for 子 in 親.children() {
                if let Some(格納先) = 親添字一覧.get_mut(子.index()) {
                    *格納先 = Some(親.index());
                }
            }
        }
        Self { 親添字一覧 }
    }

    /// 与えたノード自身と祖先のうち、単位行列でない変換を持つものを根の側へ向かう順で集める。
    /// 注意: 遡る回数をノード数で抑える。glTFの階層が閉路を持つ壊れた文書でも遡りが止まらなくなることを防ぐためである。
    pub(super) fn 根まで遡って変換を持つノードを集める(&self, 文書: &gltf::Document, ノード: &gltf::Node<'_>) -> Vec<対象位置> {
        let mut 集めた位置 = Vec::new();
        let mut 現在 = Some(ノード.index());
        for _ in 0..self.親添字一覧.len() {
            let Some(添字) = 現在 else { break };
            let 単位行列でない対象 = 文書.nodes().nth(添字).filter(|対象| 対象.transform().matrix() != 単位行列);
            if let Some(対象) = 単位行列でない対象 {
                集めた位置.push(対象位置::ノード {
                    添字, 名前: 名前を写す(対象.name())
                });
            }
            現在 = self.親添字一覧.get(添字).copied().flatten();
        }
        集めた位置
    }
}
