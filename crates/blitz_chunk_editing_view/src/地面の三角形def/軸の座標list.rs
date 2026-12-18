//! @purpose @coupled @explain 軸の座標List: メッシュの頂点の東か南の座標を、重なりを除いて小さい順に並べた値。頂点が升目の一辺おきの格子に載ることを確認し、軸の升目の数を答える。
//!
//! 焼きは東へx番目・南へz番目の表面の格子点を、チャンクの北西の角から東へx×升目の一辺・南へz×升目の一辺の位置に置き、スカートの頂点は外周の格子点と同じ東と南に置く。
//! 参照: `crates/blitz_terrain_bake/src/terrain/surface.rs`・`crates/blitz_terrain_bake/src/terrain/vertex.rs`・`crates/blitz_terrain_bake/src/terrain/外周スカート.rs`。
//! 頂点の並び順には頼らず、座標の集まりだけから格子を読む。どの頂点も格子に載ることを確認すれば、並び順の約束が変わっても格子の読み取りを誤らないためである。

use blitz_design::{MValueObject, M不変Data};
use blitz_engine::メッシュデータ;

use super::整数への切り捨て;

/// @contract 座標が格子の上にあるとみなす、升目の一辺を単位にした整数からのずれの上限。
const 格子の上とみなすずれ: f64 = 1e-3;

/// @contract @purpose 1つの軸に許す升目の数の上限。これを越える格子を読むのは、頂点の座標が格子に載っていないことの表れである。
const 軸の升目の数の上限: u16 = 4096;

/// @proof 軸の座標Listとは、メッシュの頂点の1つの軸の座標(メートル)を、重なりを除いて小さい順に並べたもののことである。
#[derive(Debug, Clone, PartialEq)]
pub(super) struct 軸の座標List {
    座標一覧: Vec<f64>,
}

impl M不変Data for 軸の座標List {}
impl MValueObject for 軸の座標List {}

impl 軸の座標List {
    /// @explain メッシュの頂点の位置の、添字の成分(東なら0、南なら2)を並べる。
    pub(super) fn fromメッシュの成分(メッシュ: &メッシュデータ, 成分の添字: usize) -> Self {
        let mut 座標一覧: Vec<f64> = メッシュ.頂点一覧.iter().map(|頂点| 頂点.位置()).map(|位置| f64::from([位置.x(), 位置.y(), 位置.z()][成分の添字].値())).collect();
        座標一覧.sort_by(f64::total_cmp);
        座標一覧.dedup();
        Self { 座標一覧 }
    }

    /// @contract 最も小さい座標。頂点が1つも無ければ無い。
    pub(super) fn 最小の座標(&self) -> Option<f64> {
        self.座標一覧.first().copied()
    }

    /// @contract 隣り合う座標の差のうち最も小さいもの。座標が2つ未満なら無い。
    pub(super) fn 隣り合う座標の最小の差(&self) -> Option<f64> {
        self.座標一覧.windows(2).map(|対| 対[1] - 対[0]).reduce(f64::min)
    }

    /// @contract @explain どの座標も最小の座標から升目の一辺おきの格子に載るなら、最小から最大までの升目の数(1以上)。載らない座標があるか、升目の数が上限を越えれば無い。
    pub(super) fn 格子に載るなら升目の数(&self, 升目の一辺: f64) -> Option<u16> {
        let (最小, 最大) = (self.座標一覧.first()?, self.座標一覧.last()?);
        let 載る = self.座標一覧.iter().all(|座標| {
            let 升目の単位 = (座標 - 最小) / 升目の一辺;
            (升目の単位 - 升目の単位.round()).abs() < 格子の上とみなすずれ && 升目の単位 < f64::from(軸の升目の数の上限)
        });
        載る.then(|| 整数への切り捨て::値以下で最大の整数((最大 - 最小) / 升目の一辺 + 0.5, 軸の升目の数の上限).max(1))
    }
}
