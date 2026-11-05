//! 並びの鍵とは、注意して見るものを表示する順に並べるための比べる鍵のことである。比べる順は、塊・群・判定の悪さ・状態の順位・名前である。
//! 先の塊は記録が切れたものと記録なし、次の塊は経過観察中であり、記録の指す先が無いものは最後に置く。見るべきものが、移行直後に多数ある経過観察中の後ろに埋もれないためである。
//! 群の中は、行数の判定を当てるもの、宣言的データリテラル、型の分量の順にする。判定は悪い順(D・C・B)に並べる。

use std::cmp::Reverse;

use crate::conform::健康診断の判定def::健康診断の判定;
use crate::conform::記録の状態def::記録の状態;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum 表示の塊 {
    見直しが要るもの,
    経過観察中,
    記録の指す先が無いもの,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum 表示の群 {
    行数,
    宣言的データリテラル,
    型の分量,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct 並びの鍵 {
    塊: 表示の塊,
    群: 表示の群,
    判定の悪さ: Reverse<健康診断の判定>,
    状態の順位: u8,
    名前: String,
}

impl 並びの鍵 {
    pub fn from群と判定と状態と名前(群: 表示の群, 判定: 健康診断の判定, 状態: 記録の状態, 名前: String) -> Self {
        let 塊 = if 状態.見直しが要るか() { 表示の塊::見直しが要るもの } else { 表示の塊::経過観察中 };
        Self {
            塊,
            群,
            判定の悪さ: Reverse(判定),
            状態の順位: 状態.表示の順位(),
            名前,
        }
    }

    pub fn from指す先の名前(名前: String) -> Self {
        Self {
            塊: 表示の塊::記録の指す先が無いもの,
            群: 表示の群::行数,
            判定の悪さ: Reverse(健康診断の判定::A判定),
            状態の順位: 0,
            名前,
        }
    }
}
