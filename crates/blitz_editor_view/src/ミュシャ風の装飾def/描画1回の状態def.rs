//! 描画1回の状態。1回の描画のあいだ変わらない、成長度・揺れ・描画の番号の組。

use blitz_art_nouveau_ornament::植物::場面の揺れ;
use blitz_art_nouveau_ornament_egui::飾りの図形の控え::描画の番号;
use blitz_design::{MValueObject, M不変Data};

/// 描画1回の状態とは、枠の装飾の描き手が1回の描画のあいだ持つ、ページ全体の成長度と、植物の揺れと、この描画の番号の組のことである。
/// 描き手は描画ごとに作り直し、描画をまたぐ控えとは別に持つ。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct 描画1回の状態 {
    成長度: f64,
    揺れ: 場面の揺れ,
    番号: 描画の番号,
}

impl M不変Data for 描画1回の状態 {}
impl MValueObject for 描画1回の状態 {}

impl 描画1回の状態 {
    /// 成長度・揺れ・描画の番号から作る。
    pub(super) const fn from成長度と揺れと番号(成長度: f64, 揺れ: 場面の揺れ, 番号: 描画の番号) -> Self {
        Self { 成長度, 揺れ, 番号 }
    }

    /// ページ全体の成長度(0〜1)。
    pub(super) const fn 成長度(&self) -> f64 {
        self.成長度
    }

    /// 植物の揺れ。
    pub(super) const fn 揺れ(&self) -> 場面の揺れ {
        self.揺れ
    }

    /// この描画の番号。
    pub(super) const fn 番号(&self) -> 描画の番号 {
        self.番号
    }
}
