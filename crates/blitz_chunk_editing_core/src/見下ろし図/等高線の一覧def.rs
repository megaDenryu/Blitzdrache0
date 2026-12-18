//! @explain @coupled @contract @see 見下ろし図の下書きが持つ等高線の一覧と、一覧と高さ場の間の2つの計算(等高線から高さ場を生成する・高さ場から等高線を導く)。
//! 計算はブラウザ版の `等高線から高さ場を生成する計算.ts` と `高さ場から等高線を導く計算.ts` と同じ結果にする。
//! 導いた等高線から生成し直しても元の高さ場は戻らない(間隔より細かい起伏は落ちる)。
//! あわせて、見下ろし図Commandが下書きの等高線を1本足す・置き換える・除く操作と、その取り消しが除いた等高線を元の番号へ戻す操作を持つ。どの操作も一覧を値で受けて新しい一覧を返し、元の一覧を書き換えない。
//! 参照: `_doc/設計/見下ろし図による地形編集.md`「判断3」「判断5」。

use blitz_design::{MValueObject, M不変Data};

use super::等値線の線分list::等値線の線分List;
use super::等高線def::等高線;
use super::等高線から高さ場を生成できない理由def::等高線からの高さ場の生成Error;
use super::等高線で固定した格子点def::等高線で固定した格子点;
use super::等高線の番号def::等高線の番号;
use super::等高線の間隔def::等高線の間隔;
use crate::高さ場;

// @explain 導いた等値線の頂点を間引くときの、両端を結ぶ線分からの距離の許容(メートル)。
const 頂点の間引きの許容の距離: f64 = 0.5;

#[derive(Debug, Clone, PartialEq)]
pub struct 等高線List(Vec<等高線>);

impl M不変Data for 等高線List {}
impl MValueObject for 等高線List {}

impl 等高線List {
    pub fn new(等高線list: Vec<等高線>) -> Self {
        Self(等高線list)
    }

    pub fn 等高線list(&self) -> &[等高線] {
        &self.0
    }

    /// @explain 高さ場の最小から最大の高さの範囲にある、間隔の整数倍の高さごとに、等値線を抽出して連結し、頂点を間引いた等高線の一覧を導く。頂点が2つ未満の線は捨てる。
    pub fn from高さ場(高さ場: &高さ場, 間隔: 等高線の間隔) -> Self {
        let 高さの値 = || 高さ場.高さlist().iter().map(|高さ| f64::from(高さ.値()));
        let (最小, 最大) = (高さの値().fold(f64::INFINITY, f64::min), 高さの値().fold(f64::NEG_INFINITY, f64::max));
        let 間隔 = f64::from(間隔.長さ().値());
        let mut 等高線list = Vec::new();
        let mut 倍数 = (最小 / 間隔).ceil();
        while 倍数 <= (最大 / 間隔).floor() {
            let 高さ = 倍数 * 間隔;
            等高線list.extend(
                等値線の線分List::高さ場から抽出する(高さ場, 高さ)
                    .折れ線へ連結する()
                    .into_iter()
                    .filter_map(|折れ線| 折れ線.into等高線(頂点の間引きの許容の距離, 高さ)),
            );
            倍数 += 1.0;
        }
        Self(等高線list)
    }

    /// @explain @contract 等高線を拘束にして、外周を除く格子点を作り直した高さ場を生成する。等高線が0本か、同じ格子点に異なる高さの拘束が重なれば失敗する。
    pub fn try_高さ場を生成する(&self, 現在の高さ場: &高さ場) -> Result<高さ場, 等高線からの高さ場の生成Error> {
        if self.0.is_empty() {
            return Err(等高線からの高さ場の生成Error::等高線が1本も無い);
        }
        let 寸法 = 現在の高さ場.寸法();
        let 高さlist = 等高線で固定した格子点::try_from等高線list(&self.0, 寸法)?.固定していない格子点を解いた高さlist(現在の高さ場.高さlist());
        match 高さ場::try_from高さlist(寸法, 高さlist) {
            Ok(生成した) => Ok(生成した),
            Err(失敗) => panic!("同じ寸法の有限の高さの平均は高さ場になるという不変条件が破られた: {失敗}"),
        }
    }

    pub fn 本数(&self) -> usize {
        self.0.len()
    }

    /// @explain 番号の等高線。番号が一覧の外なら無い。
    pub fn 番号の等高線(&self, 番号: 等高線の番号) -> Option<&等高線> {
        self.0.get(番号.一覧の中の位置())
    }

    // @explain 末尾へ等高線を足した一覧と、足した等高線の番号を返す。
    pub(crate) fn 等高線を足した一覧(self, 線: 等高線) -> (Self, 等高線の番号) {
        let mut 等高線list = self.0;
        等高線list.push(線);
        let 番号 = 等高線の番号::from一覧の中の位置(等高線list.len() - 1);
        (Self(等高線list), 番号)
    }

    // @explain 番号の等高線を置き換えた一覧と、置き換える前の等高線を返す。番号が一覧の外なら無い。
    pub(crate) fn with番号の等高線(self, 番号: 等高線の番号, 線: 等高線) -> Option<(Self, 等高線)> {
        let mut 等高線list = self.0;
        let 前 = std::mem::replace(等高線list.get_mut(番号.一覧の中の位置())?, 線);
        Some((Self(等高線list), 前))
    }

    // @explain 番号の等高線を除いた一覧と、除いた等高線を返す。後ろの等高線の番号は1つずつ詰まる。番号が一覧の外なら無い。
    pub(crate) fn 番号の等高線を除いた一覧(self, 番号: 等高線の番号) -> Option<(Self, 等高線)> {
        if 番号.一覧の中の位置() >= self.0.len() {
            return None;
        }
        let mut 等高線list = self.0;
        let 除いた = 等高線list.remove(番号.一覧の中の位置());
        Some((Self(等高線list), 除いた))
    }

    // @explain @contract 除いた等高線を元の番号へ戻した一覧を返す。前提: 番号は、除く前の一覧で除いた等高線を指していた番号であり、本数以下である。
    pub(crate) fn 番号へ等高線を戻した一覧(self, 番号: 等高線の番号, 線: 等高線) -> Self {
        if 番号.一覧の中の位置() > self.0.len() {
            panic!("等高線を戻す番号が、除く前の一覧の番号であるという前提が破られた");
        }
        let mut 等高線list = self.0;
        等高線list.insert(番号.一覧の中の位置(), 線);
        Self(等高線list)
    }
}
