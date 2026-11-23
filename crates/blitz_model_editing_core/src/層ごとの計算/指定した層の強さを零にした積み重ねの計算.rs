//! 指定した層の直下の結果を共有し、その上の層を予算内で再計算する。
use super::積み重ねの計算の結果;
use crate::{層の積み重ね, 層の計算の結果};

impl 積み重ねの計算の結果 {
    // 最初に強さを変える層の直下までは通常の計算を共有する。上の各層にも通常の予算を適用する。
    pub(crate) fn calc指定した層の強さを零にした結果(&self, 積み重ね: &層の積み重ね, 層set: &std::collections::BTreeSet<crate::層の識別子>) -> 層の計算の結果 {
        use blitz_design::MEntity;
        let 操作list = 積み重ね.操作の層list();
        if 層set.is_empty() {
            return self.結果list[操作list.len()].結果().clone();
        }
        let 最初 = 操作list.iter().position(|層| 層set.contains(層.識別子())).unwrap_or(操作list.len());
        let mut 結果 = self.結果list[最初].clone();
        for 層 in &操作list[最初..] {
            結果 = match 層.中身() {
                crate::操作の層の中身::属性の層(crate::属性の層::シェイプキー(キーの層)) if 層set.contains(層.識別子()) => 結果.calc予算に収めた上の層の結果(キーの層.apply(結果.結果().共有メッシュ(), true)),
                _ => 結果.calc上の層の結果(層),
            };
        }
        結果.結果().clone()
    }
}
