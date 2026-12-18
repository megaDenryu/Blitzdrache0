//! @proof @purpose @external @coupled 弧長List: 曲線の媒介変数を等しい間隔に区切った点ごとに、始まりからその点までの折れ線の長さを積み上げた表。
//! 弧長の割合(曲線の長さのうち始まりから何割の位置か)を媒介変数へ写すために使う。
//! 計算は three.js の `Curve` の `getLengths` と `getUtoTmapping` を写したものであり、二分探索の手順と演算の順もそれに合わせる(ブラウザ版と同じ標本を得るため)。

use blitz_design::{MValueObject, M不変Data};

use super::曲線の点def::曲線の点;

/// @proof 弧長Listとは、媒介変数を区切った点の数と同じ長さを持ち、先頭が0で単調に増える、積み上げた折れ線の長さの配列のことである。
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct 弧長List {
    積み上げた長さ: Vec<f64>,
}

impl M不変Data for 弧長List {}
impl MValueObject for 弧長List {}

impl 弧長List {
    // @explain @contract 媒介変数0から1を等しく区切った点list(両端を含む)を順に結び、長さを積み上げる。点の数は2つ以上である。
    pub(crate) fn from区切った点list(区切った点: &[曲線の点]) -> Self {
        let mut 積み上げた長さ = Vec::with_capacity(区切った点.len());
        let mut 和 = 0.0;
        積み上げた長さ.push(0.0);
        for 隣り合う点 in 区切った点.windows(2) {
            和 += 隣り合う点[1].距離(隣り合う点[0]);
            積み上げた長さ.push(和);
        }
        Self { 積み上げた長さ }
    }

    // @explain 弧長の割合(0以上1以下)を、その弧長に当たる媒介変数へ写す。表の隣り合う2つの値の間は線形に補う。
    pub(crate) fn calc弧長の割合から媒介変数(&self, 弧長の割合: f64) -> f64 {
        let 長さ = &self.積み上げた長さ;
        let 最後 = 長さ.len() - 1;
        let 目標の長さ = 弧長の割合 * 長さ[最後];
        let 番号 = find目標より短い最後の番号(長さ, 目標の長さ);
        let 区切る数 = to実数(最後);
        if 長さ[番号] == 目標の長さ {
            return to実数(番号) / 区切る数;
        }
        let 前の長さ = 長さ[番号];
        let 区間の割合 = (目標の長さ - 前の長さ) / (長さ[番号 + 1] - 前の長さ);
        (to実数(番号) + 区間の割合) / 区切る数
    }
}

// @explain @external @contract three.js の二分探索と同じ手順で、目標の長さ以下の値を持つ最後の番号を探す。目標と等しい値を見つけたらそこで止める。
// 探す範囲は `下` 以上 `上` 未満であり、three.js の閉じた範囲の上端は `上 - 1` に当たる。中央の選び方も three.js と同じにする(値が等しい番号が続くとき、同じ番号で止まるため)。
// 先頭が0で目標が0以上であるため、番号は0を下回らない。
fn find目標より短い最後の番号(長さ: &[f64], 目標の長さ: f64) -> usize {
    let mut 下 = 0_usize;
    let mut 上 = 長さ.len();
    while 下 < 上 {
        let 中 = 下 + (上 - 1 - 下) / 2;
        if 長さ[中] < 目標の長さ {
            下 = 中 + 1;
        } else if 長さ[中] > 目標の長さ {
            上 = 中;
        } else {
            return 中;
        }
    }
    下.saturating_sub(1)
}

// @contract 表の番号を実数にする。番号は弧長Listの長さ(u32 の区切る数 + 1)より小さいため、u32 に収まる。
fn to実数(番号: usize) -> f64 {
    u32::try_from(番号).map_or(f64::from(u32::MAX), f64::from)
}
