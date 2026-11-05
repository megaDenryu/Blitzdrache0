//! 型の分量の注意とは、型の分量について注意して見る型1つと、その指標ごとの数と段・型の段・記録の状態を持つ値のことである。
//! 段が B 以上の型が注意して見るものになる。同じファイルに同じ名前の定義が複数ある型は、宣言の数が一番大きい定義で段と記録の状態を決め、表示に定義の件数と各件の数を添える。

use std::fmt;

use super::並びの鍵def::{並びの鍵, 表示の群};
use crate::conform::判定の段def::判定の段;
use crate::conform::経過観察の記録::型の分量の記録;
use crate::conform::記録の状態def::記録の状態;
use crate::型の分量::{型の所在, 型計測};

pub struct 型の分量の注意 {
    所在: 型の所在,
    型の段: 判定の段,
    内訳: String, // 指標ごとの数と段を並べた表示。型の分量の段が組む
    状態: 記録の状態,
    記録の数: Option<String>,
    宣言が走査に現れない: bool, // 記録に宣言の数があるのに、今の計測に宣言が現れない
}

impl 型の分量の注意 {
    pub fn new(計測: &型計測, 型の段: 判定の段, 内訳: String, 記録: Option<&型の分量の記録>) -> Self {
        Self {
            所在: 計測.所在.clone(),
            型の段,
            内訳,
            状態: 記録.map_or(記録の状態::記録なし, |記録| 記録.状態を決める(計測)),
            記録の数: 記録.map(型の分量の記録::数の文字列),
            宣言が走査に現れない: 記録.is_some() && 計測.宣言.一番大きい宣言().is_none(),
        }
    }

    pub const fn 状態(&self) -> 記録の状態 {
        self.状態
    }

    pub fn 並びの鍵(&self) -> 並びの鍵 {
        並びの鍵::new(表示の群::型の分量, self.型の段, self.状態, self.所在.to_string())
    }
}

impl fmt::Display for 型の分量の注意 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let 状態 = match &self.記録の数 {
            Some(数) => format!("{}(記録は{数})", self.状態),
            None => self.状態.to_string(),
        };
        let 注記 = if self.宣言が走査に現れない { "・宣言が走査に現れない" } else { "" };
        write!(f, "注意 型の分量 {} {} {状態}{注記}: {} の型「{}」", self.型の段, self.内訳, self.所在.定義ファイルの文字列(), self.所在.型名())
    }
}
