//! @proof @external @coupled @see 道路の曲線: 制御点を通る向心 Catmull-Rom 曲線(閉じない。端の外側の点は端点の鏡像で補う)と、弧長で等しく区切った標本を求める計算。
//! 計算は three.js の `CatmullRomCurve3` の `getPoint`(種類は向心)と `Curve` の `getSpacedPoints` を写したものであり、ブラウザ版の `道路スプライン.ts` の `calc標本点列` と同じ標本を返す。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「道路の約束」の規則3。

use blitz_design::{MValueObject, M不変Data};

use super::区間の三次式def::区間の三次式;
use super::弧長list::弧長List;
use super::曲線の点def::曲線の点;
use super::曲線を区切る数def::{弧長の表の既定の区切る数, 曲線を区切る数};
use super::道路の中心線の標本def::道路の中心線の標本;
use super::道路の制御点def::道路の制御点;
use crate::実数の切り捨ての計算::calc切り捨てた整数;

/// @proof 道路の曲線とは、2つ以上の制御点を順に通る、閉じない向心 Catmull-Rom 曲線のことである。
#[derive(Debug, Clone, PartialEq)]
pub struct 道路の曲線 {
    制御点: Vec<曲線の点>,
}

impl M不変Data for 道路の曲線 {}
impl MValueObject for 道路の曲線 {}

impl 道路の曲線 {
    /// @explain 制御点の列を通る曲線を作る。制御点が2つ未満の道は曲線を持たない。
    pub fn from制御点の列(制御点の列: &[道路の制御点]) -> Option<Self> {
        if 制御点の列.len() < 2 {
            return None;
        }
        Some(Self {
            制御点: 制御点の列.iter().map(道路の制御点::to曲線の点).collect(),
        })
    }

    /// @explain 曲線が通る制御点の数(2以上)。
    pub fn 制御点の数(&self) -> usize {
        self.制御点.len()
    }

    /// @explain 弧長で等しく区切った標本(両端を含めて区切る数 + 1 個)。切土盛土・泥の焼き直し・散布の除外が使う。弧長Listは200に区切る。
    pub fn calc等間隔の標本(&self, 区切る数: 曲線を区切る数) -> Vec<道路の中心線の標本> {
        self.calc弧長の表で標本(区切る数, 弧長の表の既定の区切る数)
    }

    // @explain @coupled 道路のメッシュの標本。弧長Listを、区切る数の4倍か200の大きいほうに区切る(ブラウザ版の `道路中心線標本列.ts` と同じ)。
    pub(crate) fn calc道路メッシュのための等間隔の標本(&self, 区切る数: 曲線を区切る数) -> Vec<道路の中心線の標本> {
        self.calc弧長の表で標本(区切る数, 区切る数.道路メッシュの標本のための弧長の表の区切る数())
    }

    fn calc弧長の表で標本(&self, 区切る数: 曲線を区切る数, 弧長の表の区切る数: u32) -> Vec<道路の中心線の標本> {
        let 区切った点: Vec<曲線の点> = (0..=弧長の表の区切る数).map(|番号| self.calc媒介変数の点(f64::from(番号) / f64::from(弧長の表の区切る数))).collect();
        let 表 = 弧長List::from区切った点list(&区切った点);
        (0..=区切る数.数())
            .map(|番号| 表.calc弧長の割合から媒介変数(f64::from(番号) / f64::from(区切る数.数())))
            .map(|媒介変数| 道路の中心線の標本::from曲線の点(self.calc媒介変数の点(媒介変数)))
            .collect()
    }

    // @explain 曲線全体の媒介変数(0以上1以下)の点。媒介変数を制御点の間の数で伸ばした値の整数部が区間、小数部が区間の中の位置である。
    fn calc媒介変数の点(&self, 媒介変数: f64) -> 曲線の点 {
        let 最後の区間 = self.制御点.len() - 2;
        let 伸ばした位置 = to実数(最後の区間 + 1) * 媒介変数;
        let 区間 = calc切り捨てた整数(伸ばした位置)
            .and_then(|切り捨てた値| usize::try_from(切り捨てた値).ok())
            .unwrap_or_else(|| panic!("媒介変数{媒介変数}は0以上1以下のはずである"));
        let (区間, 区間の中の位置) = if 区間 > 最後の区間 { (最後の区間, 1.0) } else { (区間, 伸ばした位置 - to実数(区間)) };
        区間の三次式::from四つの点(self.区間の四つの点(区間)).calc点(区間の中の位置)
    }

    // @explain @external @coupled 区間の手前の点・始まり・終わり・先の点。端の外側は端点の鏡像で補う。
    // 注意: 制御点が2つの道では、手前の点も先の点も「終わりの外側の鏡像」にする。three.js は2つの補う点を同じ一時変数へ書くため、手前の点が先の点で上書きされる。ブラウザ版と同じ曲線にするため、この振る舞いを写す。
    fn 区間の四つの点(&self, 区間: usize) -> [曲線の点; 4] {
        let 点 = &self.制御点;
        let 最後 = 点.len() - 1;
        let 先 = if 区間 + 2 <= 最後 { 点[区間 + 2] } else { 点[最後].相手を映した点(点[最後 - 1]) };
        let 手前 = match 区間 {
            0 if 最後 == 1 => 先,
            0 => 点[0].相手を映した点(点[1]),
            _ => 点[区間 - 1],
        };
        [手前, 点[区間], 点[区間 + 1], 先]
    }
}

// @contract 区間の数を実数にする。制御点の数は u32 に収まらないほど大きくならない。
fn to実数(数: usize) -> f64 {
    u32::try_from(数).map_or(f64::from(u32::MAX), f64::from)
}
