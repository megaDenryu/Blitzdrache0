//! 残す結果の大きさ: 層ごとの計算の結果として残すメッシュが使うメモリの大きさの見積もり。

use std::ops::Add;
use std::sync::Arc;

use blitz_design::{MValueObject, M不変Data};

use crate::{位相つきのメッシュ, 層の積み重ね, 層の計算の結果, 属性の名前, 属性の鍵, 要素の領域};

const 全領域: [要素の領域; 3] = [要素の領域::頂点, 要素の領域::辺, 要素の領域::面];

/// 残す結果の大きさとは、層ごとの計算の結果として残すメッシュが使うメモリの大きさを、要素(頂点・辺・面)の数に(1 + 属性の列の数)を掛けた値で見積もったもののことである。
/// 入力をそのまま渡して下の層の結果と `Arc` を共有する層は、新しいメモリを使わないので零である。足し合わせた合計を、予算(`層の積み重ね::残す結果の大きさの予算`)と比べる。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct 残す結果の大きさ(u64);

impl M不変Data for 残す結果の大きさ {}
impl MValueObject for 残す結果の大きさ {}

impl 残す結果の大きさ {
    // 層の結果の大きさ。下の層の結果と同じ `Arc` のメッシュを持つ層(入力をそのまま渡した層)は零である。元の形の層の結果は、下の層が無いので数える。
    pub(super) fn from結果と下の層の結果(結果: &層の計算の結果, 下の層の結果: Option<&層の計算の結果>) -> Self {
        let 共有しているか = 下の層の結果.is_some_and(|下| Arc::ptr_eq(結果.共有メッシュ(), 下.共有メッシュ()));
        if 共有しているか {
            Self::default()
        } else {
            Self(calcメッシュの大きさ(結果.メッシュ()))
        }
    }

    // 合計が予算を超えるか。
    pub(super) fn 予算を超えるか(&self) -> bool {
        self.0 > 層の積み重ね::残す結果の大きさの予算
    }
}

impl Add for 残す結果の大きさ {
    type Output = Self;

    fn add(self, 他: Self) -> Self {
        Self(self.0.saturating_add(他.0))
    }
}

// 要素の数に(1 + 属性の列の数)を掛けた大きさ。属性の列は、選択(領域ごとに高々1つ)と、名前の付いたグループの数である。
fn calcメッシュの大きさ(メッシュ: &位相つきのメッシュ) -> u64 {
    let 要素の数 = 全領域.iter().fold(0_usize, |合計, 領域| 合計.saturating_add(メッシュ.calc要素の数(*領域)));
    let 選択の列の数 = 全領域.iter().filter(|領域| メッシュ.属性(&属性の鍵::from名前と領域(属性の名前::選択, **領域)).is_some()).count();
    let 属性の列の数 = 選択の列の数.saturating_add(メッシュ.グループの名前list().len());
    let 倍率 = 属性の列の数.saturating_add(1);
    u64::try_from(要素の数).unwrap_or(u64::MAX).saturating_mul(u64::try_from(倍率).unwrap_or(u64::MAX))
}
