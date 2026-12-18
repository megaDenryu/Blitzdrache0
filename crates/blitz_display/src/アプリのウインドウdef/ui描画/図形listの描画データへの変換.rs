//! @purpose @explain @contract `egui::ClippedPrimitive`列をblitz_render::UIメッシュへ変換し、描画データのメッシュのlistの末尾へ足す。
//! `Primitive::Callback`(カスタム描画コールバック)は開発用UIでは使用しないため対象外。
//! Managed(0) を使う全メッシュ(文字・白い画素・円)は、図形を分割した実行の倍率に対応するグリフアトラスを参照する。
//! egui の頂点1つを UI の頂点へ変換する規則と、切り抜きの矩形をシザー矩形へ変換する規則は、使い回すUIメッシュへ変換するとき(`変換済み使い回すメッシュの保持`)も同じものを使う。2つの道で変換の仕方が違うと、同じメッシュがどちらの道を通ったかで画素が変わるためである。

use super::描画用のテクスチャ識別子def::描画用のテクスチャ識別子;
use super::{論理座標の実数, 論理座標の矩形, 論理画素あたりの物理画素数};

/// @explain egui がテッセレーションした図形のlistを、その順のまま UI メッシュにして`メッシュlist`の末尾へ足す。
pub(super) fn メッシュlistへ足す(メッシュlist: &mut Vec<blitz_render::UIメッシュ>, 図形list: &[egui::ClippedPrimitive], 倍率: 論理画素あたりの物理画素数) {
    メッシュlist.extend(図形list.iter().filter_map(|項目| toメッシュ(項目, 倍率)));
}

fn toメッシュ(項目: &egui::ClippedPrimitive, 倍率: 論理画素あたりの物理画素数) -> Option<blitz_render::UIメッシュ> {
    let egui::epaint::Primitive::Mesh(mesh) = &項目.primitive else {
        return None;
    };
    if mesh.vertices.is_empty() || mesh.indices.is_empty() {
        return None;
    }
    let 頂点一覧 = mesh.vertices.iter().map(|頂点| to_ui頂点(頂点, 倍率)).collect();
    Some(blitz_render::UIメッシュ {
        頂点とインデックス: blitz_render::UIメッシュの頂点とインデックス::この描画だけ {
            頂点一覧,
            インデックス一覧: mesh.indices.clone(),
        },
        テクスチャ識別子: 描画用のテクスチャ識別子::from_eguiの識別子と倍率(mesh.texture_id, 倍率).to_uiテクスチャid(),
        シザー矩形px: to_uiシザー矩形px(項目.clip_rect, 倍率),
    })
}

/// @explain egui の頂点1つを、位置をその実行の倍率で物理画素へ変換し、画像上の座標と色を保った UI の頂点にする。
pub(super) fn to_ui頂点(頂点: &egui::epaint::Vertex, 倍率: 論理画素あたりの物理画素数) -> blitz_render::UI頂点 {
    blitz_render::UI頂点 {
        位置px: [to頂点の物理画素の位置(頂点.pos.x, 倍率), to頂点の物理画素の位置(頂点.pos.y, 倍率)],
        テクスチャ座標: [頂点.uv.x, 頂点.uv.y],
        色rgba8: 頂点.color.to_array(),
    }
}

/// @explain @contract egui の切り抜きの矩形を、シーンを描く矩形と同じ丸めでシザー矩形にする。
/// 前提: eguiのクリップ矩形は非数の座標を持たない。クリップしないことを表す `Rect::EVERYTHING` の無限大は受け入れ、丸めの際にウインドウの端へ収める。
pub(super) fn to_uiシザー矩形px(切り抜き: egui::Rect, 倍率: 論理画素あたりの物理画素数) -> blitz_render::UIシザー矩形px {
    let クリップ矩形 = 論理座標の矩形::try_from_eguiの矩形(切り抜き).unwrap_or_else(|エラー| panic!("eguiのクリップ矩形を論理座標の矩形にできない(eguiの不変条件が破れている): {エラー}"));
    クリップ矩形.to_uiシザー矩形px(倍率)
}

fn to頂点の物理画素の位置(論理座標: f32, 倍率: 論理画素あたりの物理画素数) -> f32 {
    倍率.to物理画素の実数(論理座標の実数::from_eguiの座標(論理座標)).ui頂点の位置としてレンダラーへ渡す値()
}
