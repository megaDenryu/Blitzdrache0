//! @explain @contract @coupled egui の画像の区別と描画用 ID の符号化を担う。Managed(0) の判定はこの型の構築時に行い、ミラーとメッシュは同じ識別子を使う。
//! 符号化した値を4で割った余りは、共有の Managed が0、User が1、倍率別のグリフアトラスが2である。共有の番号は u64::MAX / 4 以下でなければならない。

use blitz_design::{MValueObject, M不変Data};

use super::論理画素あたりの物理画素数;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum テクスチャKind {
    共有(egui::TextureId),
    グリフアトラス(論理画素あたりの物理画素数),
}

impl M不変Data for テクスチャKind {}
impl MValueObject for テクスチャKind {}

// @explain 描画用のテクスチャ識別子とは、共有する画像か倍率別のグリフアトラスかを区別し、描画用 ID への変換を持つ値である。
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) struct 描画用のテクスチャ識別子 {
    種類: テクスチャKind,
}

impl M不変Data for 描画用のテクスチャ識別子 {}
impl MValueObject for 描画用のテクスチャ識別子 {}

impl 描画用のテクスチャ識別子 {
    pub(super) fn from_eguiの識別子と倍率(識別子: egui::TextureId, 倍率: 論理画素あたりの物理画素数) -> Self {
        let 種類 = match 識別子 {
            egui::TextureId::Managed(0) => テクスチャKind::グリフアトラス(倍率),
            共有の識別子 => テクスチャKind::共有(共有の識別子),
        };
        Self { 種類 }
    }

    pub(super) fn グリフアトラスの倍率(self) -> Option<論理画素あたりの物理画素数> {
        match self.種類 {
            テクスチャKind::グリフアトラス(倍率) => Some(倍率),
            テクスチャKind::共有(_) => None,
        }
    }

    pub(super) fn to_uiテクスチャid(self) -> blitz_render::UIテクスチャID {
        let (番号, 系列) = match self.種類 {
            テクスチャKind::共有(egui::TextureId::Managed(番号)) => (番号, 0),
            テクスチャKind::共有(egui::TextureId::User(番号)) => (番号, 1),
            テクスチャKind::グリフアトラス(倍率) => (u64::from(倍率.toビット列()), 2),
        };
        let 値 = 番号.checked_mul(4).and_then(|値| 値.checked_add(系列)).unwrap_or_else(|| panic!("eguiのテクスチャの番号が描画用IDの系列へ収まらない: {番号}"));
        blitz_render::UIテクスチャID::new(値)
    }
}
