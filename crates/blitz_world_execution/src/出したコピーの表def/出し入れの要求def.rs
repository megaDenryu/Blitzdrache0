//! @explain 出し入れの要求の1件。出したコピーの表が、出すか消すかを受けるたびに1件を作る。

use super::出したコピーdef::出したコピー;
use super::出したコピーのハンドルdef::出したコピーのハンドル;

/// @explain @purpose 出し入れの要求とは、ゲームのコードが固定刻みの中で頼んだ「出す」か「消す」の1件を、描画の側へ渡すための値のことである。
/// 世界実行は描画束の番号を知らず、描画の側はこの値だけを読んで束を追加するか解除する。
#[derive(Debug, Clone, PartialEq)]
pub enum 出し入れの要求 {
    出す(コピーを出す要求),
    消す(出したコピーのハンドル),
}

impl blitz_design::M不変Data for 出し入れの要求 {}

#[derive(Debug, Clone, PartialEq)]
pub struct コピーを出す要求 {
    ハンドル: 出したコピーのハンドル,
    コピー: 出したコピー,
}

impl blitz_design::M不変Data for コピーを出す要求 {}

impl コピーを出す要求 {
    pub(super) fn new(ハンドル: 出したコピーのハンドル, コピー: 出したコピー) -> Self {
        Self { ハンドル, コピー }
    }

    /// @explain @coupled 出したコピーのハンドル。描画の側は、このハンドルから描画束の番号への表を持つ。
    pub fn ハンドル(&self) -> 出したコピーのハンドル {
        self.ハンドル
    }

    pub fn コピー(&self) -> &出したコピー {
        &self.コピー
    }
}
