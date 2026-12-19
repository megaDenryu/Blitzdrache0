//! @explain @contract @see 組めなかったチャンクの中身: 世界の書き出しが、シーン構造のチャンクの部分木からチャンクの中身をベイクできなかったチャンクの座標と、プレハブの書き出しが断った理由。書き出しはベイクの全体を止めず、このチャンクの中身を出力せず、地形だけを出す。
//! 参照: `_doc/設計/チャンクの中身の書き出しとストリーミングの実装の設計.md` の決めF(ベイクできないチャンクは全体を止めない)と契約5。

use std::sync::Arc;

use blitz_asset_compiler::チャンク座標;
use blitz_design::M不変Data;
use blitz_prefab_editing_export::プレハブの書き出しError;

/// @proof @contract 組めなかったチャンクの中身とは、中身を組めなかったチャンクの座標と、組めなかった理由(プレハブの書き出しの型付きのエラー)の組のことである。画面の文は理由の型から作り、理由の `Display` はログに使う。
/// @external 理由は入出力のエラーを含みうるため複製できないので、共有して持つ。書き出した世界を複製しても、理由は同じ1つを指す。
#[derive(Debug, Clone)]
pub struct 組めなかったチャンクの中身 {
    座標: チャンク座標,
    理由: Arc<プレハブの書き出しError>,
}

impl M不変Data for 組めなかったチャンクの中身 {}

impl 組めなかったチャンクの中身 {
    pub(crate) fn from座標と理由(座標: チャンク座標, 理由: プレハブの書き出しError) -> Self {
        Self { 座標, 理由: Arc::new(理由) }
    }

    pub fn 座標(&self) -> チャンク座標 {
        self.座標
    }

    pub fn 理由(&self) -> &プレハブの書き出しError {
        &self.理由
    }
}
