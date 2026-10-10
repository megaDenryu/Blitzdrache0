//! 開発用UIメッシュ1つぶん(頂点・インデックス・テクスチャ・シザー矩形)。
//! 参照: `_doc/開発スレッド/開発スレッド_2026-07-20_M0実装.md`「判断33」。

use crate::ui切り取り枠::UIシザー矩形px;
use crate::uiテクスチャ識別子::UIテクスチャID;
use crate::ui頂点::UI頂点;

/// egui1メッシュぶんの描画データ。フレームごとに毎回作り直す(即時モード)。
#[derive(Debug, Clone, PartialEq)]
pub struct UIメッシュ {
    pub 頂点一覧: Vec<UI頂点>,
    pub インデックス一覧: Vec<u32>,
    pub テクスチャ識別子: UIテクスチャID,
    pub シザー矩形px: UIシザー矩形px,
}
