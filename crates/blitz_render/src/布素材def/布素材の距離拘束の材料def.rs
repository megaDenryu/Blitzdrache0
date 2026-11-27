//! 布素材の距離拘束の材料: 布素材の生成関数が受け取る、距離拘束の部分の検証前の値の組。検証は`布素材の距離拘束`の生成が行う。

use blitz_design::M不変Data;

use super::coloring::布の彩色の区間;

/// 距離拘束の引数バイト列と、その色の区間listの組。
#[derive(Debug, Clone)]
pub struct 布素材の距離拘束の材料 {
    引数バイト列: Vec<u8>, // 彩色で並べ替えた順の距離拘束(点a・点bの添字・静止長・コンプライアンス)
    色の区間list: Vec<布の彩色の区間>,
}

impl 布素材の距離拘束の材料 {
    pub fn from拘束の引数バイト列と色の区間list(拘束の引数バイト列: Vec<u8>, 色の区間list: Vec<布の彩色の区間>) -> Self {
        Self {
            引数バイト列: 拘束の引数バイト列,
            色の区間list,
        }
    }

    pub(super) fn 引数バイト列(&self) -> &[u8] {
        &self.引数バイト列
    }

    /// 検証へ中身を移す。順に引数バイト列と色の区間listである。
    pub(super) fn into引数バイト列と色の区間list(self) -> (Vec<u8>, Vec<布の彩色の区間>) {
        (self.引数バイト列, self.色の区間list)
    }
}

impl M不変Data for 布素材の距離拘束の材料 {}
