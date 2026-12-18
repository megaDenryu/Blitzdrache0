//! @purpose @explain 布素材の目標拘束の材料: 布素材の生成関数が受け取る、目標拘束の部分の検証前の値の組。
//! 同じ`Vec<u8>`の引数が2つ並ぶため、既定の値から`with〜`で1つずつ置き換えて作る。検証は`布素材の目標拘束`の生成が行う。

use blitz_design::M不変Data;

use super::目標の更新対応def::目標の更新対応;

/// @explain 目標拘束の引数バイト列と、目標位置の初期バイト列と、目標の更新対応listの組。既定は目標拘束を持たない空の組である。
#[derive(Debug, Clone, Default)]
pub struct 布素材の目標拘束の材料 {
    引数バイト列: Vec<u8>,             // 目標拘束ごと8バイト(粒子添字・コンプライアンス)。世界固定点・アタッチ・掴みの枠
    目標位置の初期バイト列: Vec<u8>,   // 目標拘束ごと16バイト(目標位置xyz・有効)。動く目標と介入がGPUで書き換える
    更新対応list: Vec<目標の更新対応>, // 反復の前にスキン済み頂点の位置をその目標へ写す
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
    pub fn with目標の更新対応list(self, 目標の更新対応list: Vec<目標の更新対応>) -> Self {
        Self {
            更新対応list: 目標の更新対応list, ..self
        }
    }

    pub(super) fn 引数バイト列(&self) -> &[u8] {
        &self.引数バイト列
    }

    pub(super) fn 目標位置の初期バイト列(&self) -> &[u8] {
        &self.目標位置の初期バイト列
    }

    /// @explain 検証へ中身を移す。順に引数バイト列・目標位置の初期バイト列・更新対応listである。
    pub(super) fn into引数と目標位置と更新対応list(self) -> (Vec<u8>, Vec<u8>, Vec<目標の更新対応>) {
        (self.引数バイト列, self.目標位置の初期バイト列, self.更新対応list)
    }
}

impl M不変Data for 布素材の目標拘束の材料 {}
