//! ノードの到達範囲: どのシーンの根からも、子をたどって届くノードの集まり。

use blitz_design::{MValueObject, M不変Data};

use gltf::{Document, Node};

/// ノードの到達範囲とは、ファイルのどれかのシーンの根から、子をたどって届くノードの集まりのことである。閉路や2つの親を持つ壊れた木でも、無限に回らずに数え終える。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ノードの到達範囲 {
    届いたか: Vec<bool>,
}

impl M不変Data for ノードの到達範囲 {}
impl MValueObject for ノードの到達範囲 {}

impl ノードの到達範囲 {
    /// ファイルの全部のシーンの根からたどれるノードを集める。
    pub(crate) fn from全部のシーン(gltf: &Document) -> Self {
        let ノードlist: Vec<Node> = gltf.nodes().collect();
        let mut 届いたか = vec![false; ノードlist.len()];
        let mut 積んだ番号: Vec<usize> = gltf.scenes().flat_map(|シーン| シーン.nodes().map(|ノード| ノード.index()).collect::<Vec<_>>()).collect();
        while let Some(番号) = 積んだ番号.pop() {
            if 届いたか[番号] {
                continue;
            }
            届いたか[番号] = true;
            積んだ番号.extend(ノードlist.get(番号).into_iter().flat_map(|ノード| ノード.children().map(|子| 子.index()).collect::<Vec<_>>()));
        }
        Self { 届いたか }
    }

    /// どのシーンからも届かないノードの数。
    pub(crate) fn 届かないノードの数(&self) -> usize {
        self.届いたか.iter().filter(|届いた| !**届いた).count()
    }
}
