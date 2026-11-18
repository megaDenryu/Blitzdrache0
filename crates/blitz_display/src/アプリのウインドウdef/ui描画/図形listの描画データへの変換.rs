//! `egui::ClippedPrimitive`列をblitz_render::UI描画データへ変換する。
//! `Primitive::Callback`(カスタム描画コールバック)は開発用UIでは使用しないため対象外。
//! Managed(0) を使う全メッシュ(文字・白い画素・円)は、図形を分割した実行の倍率に対応するグリフアトラスを参照する。

use super::描画用のテクスチャ識別子def::描画用のテクスチャ識別子;
use super::{点あたり画素数, 論理座標の実数, 論理座標の矩形};

pub(super) fn to_ui描画データ(図形list: &[egui::ClippedPrimitive], 倍率: 点あたり画素数) -> blitz_render::UI描画データ {
    let メッシュ一覧 = 図形list.iter().filter_map(|項目| toメッシュ(項目, 倍率)).collect();
    blitz_render::UI描画データ { メッシュ一覧 }
}

fn toメッシュ(項目: &egui::ClippedPrimitive, 倍率: 点あたり画素数) -> Option<blitz_render::UIメッシュ> {
    let egui::epaint::Primitive::Mesh(mesh) = &項目.primitive else {
        return None;
    };
    if mesh.vertices.is_empty() || mesh.indices.is_empty() {
        return None;
    }
    let 頂点一覧 = mesh
        .vertices
        .iter()
        .map(|頂点| blitz_render::UI頂点 {
            位置px: [to頂点の物理画素の位置(頂点.pos.x, 倍率), to頂点の物理画素の位置(頂点.pos.y, 倍率)],
            テクスチャ座標: [頂点.uv.x, 頂点.uv.y],
            色rgba8: 頂点.color.to_array(),
        })
        .collect();
    // 前提: eguiのクリップ矩形は非数の座標を持たない。クリップしないことを表す `Rect::EVERYTHING` の無限大は受け入れ、丸めの際にウィンドウの端へ収める。
    let クリップ矩形 = 論理座標の矩形::try_from_eguiの矩形(項目.clip_rect).unwrap_or_else(|誤り| panic!("eguiのクリップ矩形を論理座標の矩形にできない(eguiの不変条件が破れている): {誤り}"));
    Some(blitz_render::UIメッシュ {
        頂点一覧,
        インデックス一覧: mesh.indices.clone(),
        テクスチャ識別子: 描画用のテクスチャ識別子::from_eguiの識別子と倍率(mesh.texture_id, 倍率).to_uiテクスチャid(),
        シザー矩形px: クリップ矩形.to_uiシザー矩形px(倍率),
    })
}

fn to頂点の物理画素の位置(論理座標: f32, 倍率: 点あたり画素数) -> f32 {
    倍率.to物理画素の実数(論理座標の実数::from_eguiの座標(論理座標)).ui頂点の位置としてレンダラーへ渡す値()
}
