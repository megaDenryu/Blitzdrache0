//! egui::TextureId と実行の倍率から描画用の ID への写像。4で割った余りが、通常の Managed は0、User は1、倍率別のフォントのアトラスは2になる。
//! 番号の飽和で別のテクスチャを同じ ID にしないため、通常の番号は u64 の4分の1以内でなければならない。

use super::点あたり画素数;

pub(super) fn to_uiテクスチャid(id: egui::TextureId, 倍率: 点あたり画素数) -> blitz_render::UIテクスチャID {
    let (番号, 系列) = match id {
        egui::TextureId::Managed(0) => return 倍率.toフォントのアトラスの識別子(),
        egui::TextureId::Managed(番号) => (番号, 0),
        egui::TextureId::User(番号) => (番号, 1),
    };
    let 値 = 番号.checked_mul(4).and_then(|値| 値.checked_add(系列)).unwrap_or_else(|| panic!("eguiのテクスチャの番号が描画用IDの系列へ収まらない: {番号}"));
    blitz_render::UIテクスチャID::new(値)
}
