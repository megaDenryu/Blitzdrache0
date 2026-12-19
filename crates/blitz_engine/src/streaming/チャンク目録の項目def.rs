//! @purpose @see チャンク目録の1つの座標の項目。1つの座標を1回の読み込みで地形と中身を一緒に読むため、目録は座標ごとに両方のアセットIDを組で持つ。
//! 参照: `_doc/設計/チャンクストリーミング.md`「チャンク目録」

use crate::アセットID;

/// @contract チャンク目録の項目とは、1つのチャンク座標の、地形のシーンデータのアセットID(必ずある)と、チャンクの中身のアセットID(無いことがある)の組のことである。中身だけを持つ項目は作れない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct チャンク目録の項目 {
    地形: アセットID,
    中身: Option<アセットID>,
}

impl blitz_design::M不変Data for チャンク目録の項目 {}
impl blitz_design::MValueObject for チャンク目録の項目 {}

impl チャンク目録の項目 {
    /// @explain 中身を持たない、地形だけの項目を作る。
    pub fn from地形(地形: アセットID) -> Self {
        Self { 地形, 中身: None }
    }

    #[must_use]
    pub fn with中身(self, 中身: アセットID) -> Self {
        Self { 中身: Some(中身), ..self }
    }

    pub fn 地形(&self) -> &アセットID {
        &self.地形
    }

    pub fn 中身(&self) -> Option<&アセットID> {
        self.中身.as_ref()
    }

    /// @explain 項目が指すアセットIDを、地形、中身の順に返す。
    pub fn iter指すアセット(&self) -> impl Iterator<Item = &アセットID> {
        std::iter::once(&self.地形).chain(self.中身.as_ref())
    }
}
