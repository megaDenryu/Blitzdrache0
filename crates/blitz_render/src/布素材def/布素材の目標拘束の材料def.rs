//! 布素材の目標拘束の材料: 布素材の生成の口が受け取る、目標拘束の部分の検証前の値の組。
//! 同じ`Vec<u8>`の引数が2つ並ぶため、既定の値から`with〜`で1つずつ置き換えて作る。検証は`布素材の目標拘束`の生成が行う。

use blitz_design::{MParameter, M不変Data};

use super::目標の更新対応def::目標の更新対応;

/// 目標拘束の引数バイト列と、目標位置の初期バイト列と、目標の更新対応一覧の組。既定は目標拘束を持たない空の組である。
#[derive(Debug, Clone, Default)]
pub struct 布素材の目標拘束の材料 {
    pub(super) 引数バイト列: Vec<u8>,             // 目標拘束ごと8バイト(粒子添字・コンプライアンス)。世界固定点・アタッチ・掴みの枠
    pub(super) 目標位置の初期バイト列: Vec<u8>,   // 目標拘束ごと16バイト(目標位置xyz・有効)。動く目標と介入がGPUで書き換える
    pub(super) 更新対応一覧: Vec<目標の更新対応>, // 反復の前にスキン済み頂点の位置をその目標へ写す
}

impl 布素材の目標拘束の材料 {
    #[must_use]
    pub fn with目標拘束の引数バイト列(self, 目標拘束の引数バイト列: Vec<u8>) -> Self {
        Self {
            引数バイト列: 目標拘束の引数バイト列, ..self
        }
    }

    #[must_use]
    pub fn with目標位置の初期バイト列(self, 目標位置の初期バイト列: Vec<u8>) -> Self {
        Self { 目標位置の初期バイト列, ..self }
    }

    #[must_use]
    pub fn with目標の更新対応一覧(self, 目標の更新対応一覧: Vec<目標の更新対応>) -> Self {
        Self {
            更新対応一覧: 目標の更新対応一覧, ..self
        }
    }
}

impl M不変Data for 布素材の目標拘束の材料 {}
impl MParameter for 布素材の目標拘束の材料 {}
