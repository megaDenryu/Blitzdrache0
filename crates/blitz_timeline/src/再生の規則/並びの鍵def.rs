//! 呼び出しを呼ぶ順に並べる鍵。判断3の「同じ時刻なら 出た → 印 → 入った の順、さらに同じならトラックの並びの順、同じトラックなら箱と印の並びの順」を、鍵の比べ方で表す。

use crate::{タイムラインの時刻, トラックの番号};

/// 同じ時刻の中の段階。出た側が先、次に印、最後に入った側である。宣言の順が、並べる順である。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum 並びの段階 {
    出た側,
    印,
    入った側,
}

/// 並びの鍵とは、呼び出しを呼ぶ順に並べるために、呼び出しから取り出す比べる値の組のことである。フィールドの宣言の順に比べる。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct 並びの鍵 {
    pub(crate) 起きる時刻: タイムラインの時刻,
    pub(crate) 段階: 並びの段階,
    pub(crate) トラック: トラックの番号,
    pub(crate) 項目の位置: usize, // 箱の番号か印の番号の位置。同じトラックの箱と印の並びの順を保つ
    pub(crate) 写すの後か: bool,  // 写す(長さ)は自分の出たの直前に呼ぶので、写すは false、出たとそれ以外は true
}
