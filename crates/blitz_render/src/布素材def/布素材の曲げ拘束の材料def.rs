//! 布素材の曲げ拘束の材料: 布素材の生成の口が受け取る、曲げ拘束の部分の検証前の値の組。検証は`布素材の曲げ拘束::try_new`が行う。

use blitz_design::{MParameter, M不変Data};

use super::coloring::布の彩色の区間;

/// 曲げ拘束の引数バイト列と、その色の区間一覧の組。乗数は目標拘束の後ろに続き、色の区間は距離拘束の色の後ろに積む。
#[derive(Debug, Clone)]
pub struct 布素材の曲げ拘束の材料 {
    pub(super) 引数バイト列: Vec<u8>, // 彩色で並べ替えた順の曲げ拘束(4点の添字・静止角・曲げのコンプライアンス)
    pub(super) 色の区間一覧: Vec<布の彩色の区間>,
}

impl 布素材の曲げ拘束の材料 {
    pub fn new(曲げ拘束の引数バイト列: Vec<u8>, 曲げの色の区間一覧: Vec<布の彩色の区間>) -> Self {
        Self {
            引数バイト列: 曲げ拘束の引数バイト列,
            色の区間一覧: 曲げの色の区間一覧,
        }
    }
}

impl M不変Data for 布素材の曲げ拘束の材料 {}
impl MParameter for 布素材の曲げ拘束の材料 {}
