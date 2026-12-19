//! @see `_doc/設計/チャンクの中身の書き出しとストリーミングの実装の設計.md` の決めF(ベイクできないチャンクは全体を止めず、そのチャンクは地形だけを書き出す)と契約5。

use std::fmt;
use std::sync::Arc;

use blitz_asset_compiler::チャンク座標;
use blitz_design::M不変Data;
use blitz_prefab_editing_export::プレハブの書き出しError;

/// @proof 組めなかったチャンクの中身とは、中身を組めなかったチャンクの座標と、プレハブの書き出しが断った理由の組のことである。`Display` の1行は、ログとお知らせの詳しい内容と標準出力に使う。画面の1行には件数だけを出す。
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

impl fmt::Display for 組めなかったチャンクの中身 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "チャンク({}, {})の中身を組めなかったので、地形だけを書き出した: {}", self.座標.x(), self.座標.z(), self.理由)
    }
}
