//! 面の角の拾い方: UV のパネルで左ボタンを離したときに、拾う範囲と選び方から、選んだ面の角の識別子の集合を求める計算。受け取るのは拾う範囲・選び方・拾う半径であり、返すのは選んだ面の角の識別子の集合である(`.claude/規約/コード/分割.md` の切り出しの根拠義務の条5)。
//! クリックでは、拾う半径の中で一番近い、UV を置いた面の角を拾う。島の選び方では、近い面の角が無ければ、クリックした点を含む面(全部の角に UV を置いた面)の面の角を拾う。矩形では、矩形の中にある、UV を置いた面の角を全部拾う。
//! 島の選び方では、拾った面の角を含む UV のつながりの島の全部の面の角を選ぶ。面の角の選び方のクリックでは、拾った面の角と同じ頂点で同じ UV の位置にある面の角をまとめて選ぶ。図の上で1つの点に重なった同じ頂点の面の角は、クリックで選び分けられないためである。
//! 未設定の面の角は描かないため、どの拾い方でも拾わない。ただし、島に入っている未設定の面の角は、島の選び方で島ごと選ぶ。

use std::cmp::Ordering;
use std::collections::BTreeSet;

use blitz_editor_view::図の上の距離;
use blitz_model_editing_core::{calc_uvのつながりの島list, 面の角のUV, 面の角の番号, 面の角の識別子};
use sengen_egui::{図の点, 図の矩形};

use super::映しているUVの層;
use crate::uvのパネルdef::uvの図の座標::{図の点へ写す, 多角形の中か, 矩形の中か};
use crate::uvのパネルdef::uvの選び方def::UVの選び方;
use crate::uvのパネルdef::ドラッグの区間def::拾う範囲;

impl 映しているUVの層<'_> {
    /// 拾う範囲と選び方から選んだ面の角の識別子の集合。拾う半径は UV の長さである。何も拾わなければ空である。
    pub(crate) fn calc選んだ面の角set(&self, 範囲: 拾う範囲, 選び方: UVの選び方, 拾う半径: 図の上の距離) -> BTreeSet<面の角の識別子> {
        let 選んだ番号set = match (範囲, 選び方) {
            (拾う範囲::点(点), UVの選び方::面の角) => self.find近い面の角(点, 拾う半径).map(|拾った| self.calc同じ点の面の角set(拾った)).unwrap_or_default(),
            (拾う範囲::点(点), UVの選び方::島) => self
                .find近い面の角(点, 拾う半径)
                .or_else(|| self.find点を含む面の面の角(点))
                .map(|拾った| self.calc島の面の角set(&BTreeSet::from([拾った])))
                .unwrap_or_default(),
            (拾う範囲::矩形(矩形), UVの選び方::面の角) => self.calc矩形の中の面の角set(矩形),
            (拾う範囲::矩形(矩形), UVの選び方::島) => self.calc島の面の角set(&self.calc矩形の中の面の角set(矩形)),
        };
        self.メッシュ.calc面の角の識別子set(&選んだ番号set)
    }

    // 点から拾う半径の中で一番近い、UV を置いた面の角。同じ距離なら面の角の番号の小さい方である。選んだ面の角を動かすかを決める計算(`面の角の動かし方`)も使う。
    pub(super) fn find近い面の角(&self, 点: 図の点, 拾う半径: 図の上の距離) -> Option<面の角の番号> {
        self.iter_uvを置いた面の角()
            .map(|(面の角, _, 位置)| (面の角, 図の上の距離::from二点(点, 図の点へ写す(位置))))
            .filter(|(_, 距離)| *距離 <= 拾う半径)
            .min_by(|(_, 甲), (_, 乙)| 甲.partial_cmp(乙).unwrap_or(Ordering::Equal))
            .map(|(面の角, _)| 面の角)
    }

    // 拾った面の角と同じ頂点で、同じ UV の位置にある、UV を置いた面の角の集合(拾った面の角を含む)。
    fn calc同じ点の面の角set(&self, 拾った: 面の角の番号) -> BTreeSet<面の角の番号> {
        let Some((_, 頂点, 位置)) = self.iter_uvを置いた面の角().find(|(面の角, _, _)| *面の角 == 拾った) else {
            return BTreeSet::new();
        };
        self.iter_uvを置いた面の角().filter(|(_, 他の頂点, 他の位置)| *他の頂点 == 頂点 && *他の位置 == 位置).map(|(面の角, _, _)| 面の角).collect()
    }

    // 矩形の中にある、UV を置いた面の角の集合。
    fn calc矩形の中の面の角set(&self, 矩形: 図の矩形) -> BTreeSet<面の角の番号> {
        self.iter_uvを置いた面の角().filter(|(_, _, 位置)| 矩形の中か(矩形, 図の点へ写す(*位置))).map(|(面の角, _, _)| 面の角).collect()
    }

    // 拾った面の角のどれかを含む UV のつながりの島の、全部の面の角の集合。
    fn calc島の面の角set(&self, 拾った: &BTreeSet<面の角の番号>) -> BTreeSet<面の角の番号> {
        calc_uvのつながりの島list(self.メッシュ).into_iter().filter(|島| 島.iter().any(|面の角| 拾った.contains(面の角))).flatten().collect()
    }

    // 点を含む面(全部の角に UV を置いた面)の、最初の面の角。重なる面があれば、面の並びの先の面である。
    fn find点を含む面の面の角(&self, 点: 図の点) -> Option<面の角の番号> {
        self.calc面ごとの角list().into_iter().find_map(|角list| {
            let 頂点list: Option<Vec<図の点>> = 角list
                .iter()
                .map(|(_, uv)| match uv {
                    面の角のUV::置いた(位置) => Some(図の点へ写す(*位置)),
                    面の角のUV::未設定 => None,
                })
                .collect();
            let 最初の面の角 = 角list.first().map(|(面の角, _)| *面の角);
            最初の面の角.filter(|_| 頂点list.is_some_and(|頂点list| 多角形の中か(&頂点list, 点)))
        })
    }
}
