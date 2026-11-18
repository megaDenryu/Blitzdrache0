//! 布素材の距離拘束の材料: 布素材の生成の口が受け取る、距離拘束の部分の検証前の値の組。検証は`布素材の距離拘束`の生成が行う。

use blitz_design::{MParameter, M不変Data};

use super::coloring::布の彩色の区間;

/// 距離拘束の引数バイト列と、その色の区間一覧の組。
#[derive(Debug, Clone)]
pub struct 布素材の距離拘束の材料 {
    pub(super) 引数バイト列: Vec<u8>, // 彩色で並べ替えた順の距離拘束(a添字・b添字・静止長・コンプライアンス)
    pub(super) 色の区間一覧: Vec<布の彩色の区間>,
}

impl 布素材の距離拘束の材料 {
    pub fn new(拘束の引数バイト列: Vec<u8>, 色の区間一覧: Vec<布の彩色の区間>) -> Self {
        Self {
            引数バイト列: 拘束の引数バイト列,
            色の区間一覧,
        }
    }
}

impl M不変Data for 布素材の距離拘束の材料 {}
impl MParameter for 布素材の距離拘束の材料 {}
