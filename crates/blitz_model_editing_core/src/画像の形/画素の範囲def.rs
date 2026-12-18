//! @explain 画素の範囲: ストロークが1回に足す軌跡が塗るかもしれない画素を囲む、画像の中の矩形。触れる区画と、区画ごとに測る行と列を決める。

use std::ops::Range;

use blitz_design::{MValueObject, M不変Data};

use super::{ブラシの軌跡の線分, 区画の位置, 画像の区画, 画像の寸法, 画素で数えた半径};

// @explain @contract 画素の範囲とは、画像の中の、列の範囲と行の範囲で囲んだ空でない矩形の画素領域のことである。範囲の終わりは含まない。
// ブラシの軌跡の線分から半径以内に中心を持つ画素は、どれもこの矩形に入る。矩形の中でも半径の外の画素はあり、それは行ごとの列の範囲と距離で除く。
#[derive(Debug, Clone, PartialEq)]
pub(super) struct 画素の範囲 {
    列: Range<u16>,
    行: Range<u16>,
}

impl M不変Data for 画素の範囲 {}
impl MValueObject for 画素の範囲 {}

impl 画素の範囲 {
    // @explain @purpose 線分の列のどれかから半径以内に中心を持つ画素をすべて含む、画像内の矩形範囲を計算する。線分が空か、画像と重ならなければ(画像の外の画素は塗らないため) `None` を返す。
    pub(super) fn calc線分listから半径以内の画素を囲む範囲(線分list: &[ブラシの軌跡の線分], 半径: 画素で数えた半径, 寸法: 画像の寸法) -> Option<Self> {
        let 半径 = 半径.画素の数();
        let mut 端の点list = 線分list.iter().flat_map(|線分| [線分.始点(), 線分.終点()]);
        let 最初の点 = 端の点list.next()?;
        let [mut 左, mut 右, mut 上, mut 下] = [最初の点.横(), 最初の点.横(), 最初の点.縦(), 最初の点.縦()];
        for 点 in 端の点list {
            (左, 右, 上, 下) = (左.min(点.横()), 右.max(点.横()), 上.min(点.縦()), 下.max(点.縦()));
        }
        let 列 = Self::calc中心が入る番号の範囲(左 - 半径..右 + 半径, 寸法.幅());
        let 行 = Self::calc中心が入る番号の範囲(上 - 半径..下 + 半径, 寸法.高さ());
        (!列.is_empty() && !行.is_empty()).then_some(Self { 列, 行 })
    }

    // @explain @purpose 画素の中心が指定の区間に入りうる番号の範囲を、0以上 `上限` 未満に収めて計算する。浮動小数の丸めで漏らさないように、両側へ1画素ずつ広く囲む。
    // 区間がすべて0より前か `上限` より後ろにあれば空の範囲を返す(画像の外の遠い点が端の画素を含む範囲を作らないようにするためである)。
    pub(super) fn calc中心が入る番号の範囲(区間: Range<f32>, 上限: u16) -> Range<u16> {
        let 始め = calc切り捨てた番号(区間.start - 1.5, 上限);
        let 終わり = if 区間.end + 0.5 >= 0.0 { (calc切り捨てた番号(区間.end + 0.5, 上限) + 1).min(上限) } else { 0 };
        始め..終わり
    }

    pub(super) fn 列(&self) -> Range<u16> {
        self.列.clone()
    }

    pub(super) fn 行(&self) -> Range<u16> {
        self.行.clone()
    }

    // @explain 矩形と重なる区画の位置を、行を優先して列の昇順に取り出す。
    pub(super) fn iter区画の位置(&self) -> impl Iterator<Item = 区画の位置> {
        let 一辺 = 画像の区画::一辺の画素の数;
        let 列の範囲 = self.列.start / 一辺..=(self.列.end - 1) / 一辺;
        let 行の範囲 = self.行.start / 一辺..=(self.行.end - 1) / 一辺;
        行の範囲.flat_map(move |行| 列の範囲.clone().map(move |列| 区画の位置::default().with列(列).with行(行)))
    }

    // @explain 矩形のうち、指定した区画に入る部分を探す。重ならなければ `None` を返す。
    pub(super) fn find区画と重なる範囲(&self, 位置: 区画の位置) -> Option<Self> {
        let 一辺 = 画像の区画::一辺の画素の数;
        let (左, 上) = (位置.列() * 一辺, 位置.行() * 一辺);
        let 列 = self.列.start.max(左)..self.列.end.min(左 + 一辺);
        let 行 = self.行.start.max(上)..self.行.end.min(上 + 一辺);
        (!列.is_empty() && !行.is_empty()).then_some(Self { 列, 行 })
    }
}

// @explain @contract 値を超えない最大の整数を、0以上 `上限` 以下に収める。値が0未満か非数なら0、`上限` より大きければ `上限` を返す。
// 小数から整数への `as` を使わずに、上位のビットから2進で決める。`上限` は画像の辺の上限4096以下なので、4096から半減させながら値と比べる。
fn calc切り捨てた番号(値: f32, 上限: u16) -> u16 {
    let mut 番号: u16 = 0;
    let mut 刻み: u16 = 画像の寸法::辺の上限;
    while 刻み > 0 {
        let 候補 = 番号 + 刻み;
        if 候補 <= 上限 && f32::from(候補) <= 値 {
            番号 = 候補;
        }
        刻み >>= 1;
    }
    番号
}
