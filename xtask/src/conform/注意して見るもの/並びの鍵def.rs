//! 並びの鍵とは、注意して見るものを表示する順に並べるための比べる鍵のことである。比べる順は、塊・群・段の悪さ・状態の順位・名前である。
//! 先の塊は記録が切れたものと記録なし、次の塊は経過観察中であり、記録の指す先が無いものは最後に置く。見るべきものが、移行直後に多数ある経過観察中の後ろに埋もれないためである。
//! 群の中は、行数の段で判定するもの、宣言的データリテラル、型の分量の順にする。段は悪い順(D・C・B)に並べる。

use std::cmp::Reverse;

use crate::conform::判定の段def::判定の段;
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
    段の悪さ: Reverse<判定の段>,
    状態の順位: u8,
    名前: String,
}

impl 並びの鍵 {
    pub fn new(群: 表示の群, 段: 判定の段, 状態: 記録の状態, 名前: String) -> Self {
        let 塊 = if 状態.見直しが要るか() { 表示の塊::見直しが要るもの } else { 表示の塊::経過観察中 };
        Self { 塊, 群, 段の悪さ: Reverse(段), 状態の順位: 状態.表示の順位(), 名前 }
    }

    pub fn 記録の指す先が無いもの(名前: String) -> Self {
        Self { 塊: 表示の塊::記録の指す先が無いもの, 群: 表示の群::行数, 段の悪さ: Reverse(判定の段::A判定), 状態の順位: 0, 名前 }
    }
}
