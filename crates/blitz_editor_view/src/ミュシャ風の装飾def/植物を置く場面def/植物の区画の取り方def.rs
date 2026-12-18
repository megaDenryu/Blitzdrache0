//! @explain 植物の区画の取り方。植物を置ける空きのどこへ、どの大きさの植物の区画を取るかの決まり。

use blitz_design::{MValueObject, M不変Data};
use sengen_egui::{縦横の論理画素, 論理画素, 論理画素の矩形};

use super::super::植物を置ける空きdef::植物を置ける空き;

/// @explain 寄せる側とは、植物の区画を空きの下端のどちらの角へ寄せるかのことである。幅いっぱいの区画では、どちらでも同じになる。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum 寄せる側 {
    /// @explain 左下の角へ寄せる。
    左,
    /// @explain 右下の角へ寄せる。
    右,
}

impl M不変Data for 寄せる側 {}
impl MValueObject for 寄せる側 {}

/// @explain 植物の区画の1辺の取り方とは、中身の矩形の同じ向きの辺に割合を掛けて上限以下に抑え、さらに空きの同じ向きの辺に収めた長さを求め、その長さが下限に届かなければ区画を取らない決まりのことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct 植物の区画の1辺の取り方 {
    割合: f64,
    上限: Option<f64>,
    下限: f64,
}

impl M不変Data for 植物の区画の1辺の取り方 {}
impl MValueObject for 植物の区画の1辺の取り方 {}

impl 植物の区画の1辺の取り方 {
    /// @explain 中身の辺に対する割合と、論理画素の下限から作る。上限は無い。
    pub(super) const fn from割合と下限(割合: f64, 下限: f64) -> Self {
        Self { 割合, 上限: None, 下限 }
    }

    #[must_use]
    pub(super) const fn with上限(self, 上限: f64) -> Self {
        Self { 上限: Some(上限), ..self }
    }

    // @contract @explain 空きの辺に収めた長さが下限に届かないときは None を返す。
    fn calc長さ(&self, 中身の辺: 論理画素, 空きの辺: 論理画素) -> Option<f64> {
        let 割合の長さ = 中身の辺.倍精度の小数にする() * self.割合;
        let 長さ = self.上限.map_or(割合の長さ, |上限| 割合の長さ.min(上限)).min(空きの辺.倍精度の小数にする());
        (長さ >= self.下限).then_some(長さ)
    }
}

/// @explain @contract 植物の区画の取り方とは、植物の区画の幅の取り方と高さの取り方と、寄せる側のことである。区画は、空きの下端に接する。空きの下端は中身の矩形の下端である。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct 植物の区画の取り方 {
    幅: 植物の区画の1辺の取り方,
    高さ: 植物の区画の1辺の取り方,
    寄せる側: 寄せる側,
}

impl M不変Data for 植物の区画の取り方 {}
impl MValueObject for 植物の区画の取り方 {}

impl 植物の区画の取り方 {
    pub(super) const fn from幅と高さと寄せる側(幅: 植物の区画の1辺の取り方, 高さ: 植物の区画の1辺の取り方, 寄せる側: 寄せる側) -> Self {
        Self { 幅, 高さ, 寄せる側 }
    }

    /// @explain @contract 植物を置ける空きに当てはめた植物の区画。幅か高さが空きに収めた長さで下限に届かなければ None を返す。
    pub(super) fn calc区画(&self, 空き: &植物を置ける空き) -> Option<論理画素の矩形> {
        let 中身の大きさ = 空き.中身の矩形().大きさ();
        let 空きの矩形 = 空き.空きの矩形();
        let 空きの大きさ = 空きの矩形.大きさ();
        let 幅 = self.幅.calc長さ(中身の大きさ.横, 空きの大きさ.横)?;
        let 高さ = self.高さ.calc長さ(中身の大きさ.縦, 空きの大きさ.縦)?;
        let 左上 = 空きの矩形.左上();
        let 右下 = 空きの矩形.右下();
        let 左 = match self.寄せる側 {
            寄せる側::左 => 左上.横.倍精度の小数にする(),
            寄せる側::右 => 右下.横.倍精度の小数にする() - 幅,
        };
        let 上 = 右下.縦.倍精度の小数にする() - 高さ;
        Some(論理画素の矩形::左上と大きさから生成する(
            縦横の論理画素::生成する(論理画素::倍精度の小数から生成する(左), 論理画素::倍精度の小数から生成する(上)),
            縦横の論理画素::生成する(論理画素::倍精度の小数から生成する(幅), 論理画素::倍精度の小数から生成する(高さ)),
        ))
    }
}
