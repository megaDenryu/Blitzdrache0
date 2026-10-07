//! 描画束を1つも持たないシーン描画資源の生成と、束1つぶんの資源を作るときに束の外から与える材料の定義。
//! 束はレンダラーを生成した後に、呼び出し側が通常の追加(`bundle_lifecycle`)で載せる。作業領域は束の追加で描画対象が増えた最初のフレームで伸び、以後はその容量を使い回す。
//! 束の生成材料をここが定義するのは、材料の中身が「生成に何が要るか」であり、束そのものの構造ではないためである。

use super::シーン描画資源;
use crate::render_scene_material::{動く個体の宣言, 頂点を書き換える描画対象の宣言};
use crate::vulkan::descriptor::シーンセットレイアウト一式;
use crate::vulkan::material_table::描画対象別の材質ID;
use crate::vulkan::transfer::ステージング経由の転送係;

/// 束1つぶんの資源を作るために束の外から与える材料。セットレイアウトと材質IDは束をまたぐ所有者から来るため、
/// 描画対象素材だけでは足りない。束を1つ追加するときに与える材料も同じ中身であるため、`束追加材料`はこの型の別名である。
pub(in crate::renderer) struct チャンク描画資源生成材料<'a> {
    pub(in crate::renderer) 転送係: ステージング経由の転送係<'a>,
    pub(in crate::renderer) セットレイアウト: &'a シーンセットレイアウト一式,
    pub(in crate::renderer) 材質id一覧: &'a [描画対象別の材質ID],                               // 材質資源表がこの束の描画対象一覧と同じ並びで発番した大域材質ID
    pub(in crate::renderer) 動く個体一覧: &'a [動く個体の宣言],                                 // この束の中で毎フレーム変換を書き換える個体の宣言。チャンクの束は1件も持たない
    pub(in crate::renderer) 頂点を書き換える描画対象一覧: &'a [頂点を書き換える描画対象の宣言], // この束の中で毎フレーム頂点を書き換える描画対象の宣言
    pub(in crate::renderer) 影の出し方: crate::描画束の影の出し方,
}

pub(in crate::renderer) type 束追加材料<'a> = チャンク描画資源生成材料<'a>;

impl シーン描画資源 {
    /// 描画束を1つも持たず、GPU資源を1つも確保しない状態を作る。
    pub(in crate::renderer) fn 生成する() -> Self {
        Self {
            影のキャスター: crate::frame_input::影のキャスター指定::通常に描く,
            チャンク一覧: Vec::new(),
            ジオメトリ入力作業領域: Vec::new(),
            距離区分別のシャドウ入力作業領域: std::array::from_fn(|_| Vec::new()),
            点光源の影の作業領域: Vec::new(),
            破棄待ち: Vec::new(),
            実破棄済みid一覧: Vec::new(),
            計数集計: super::描画計数集計::default(),
        }
    }
}
