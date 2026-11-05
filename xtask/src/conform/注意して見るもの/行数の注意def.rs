//! 行数の注意とは、行数について注意して見るファイル1つと、その段・数・記録の状態を持つ値のことである。
//! 段が B 以上のファイルと、宣言的データリテラルの記録があるファイルが、注意して見るものになる。宣言的データリテラルは段を当てない。

use std::fmt;

use super::並びの鍵def::{並びの鍵, 表示の群};
use crate::conform::判定の段def::判定の段;
use crate::conform::行数::行数の計測;
use crate::conform::経過観察の記録::行数の記録;
use crate::conform::記録の状態def::記録の状態;
use crate::conform::走査した原文の一覧::斜線で揃えたパス;

/// 行数をどう判定したか。段で判定するか、宣言的データリテラルとして段を当てないか。
#[derive(Debug, Clone, Copy)]
pub enum 行数の判定 {
    段(判定の段),
    宣言的データリテラル,
}

pub struct 行数の注意 {
    パス: 斜線で揃えたパス,
    判定: 行数の判定,
    数えた行数: usize,
    除いたマクロの本体の行数: usize,
    状態: 記録の状態,
    記録した行数: Option<usize>,
}

impl 行数の注意 {
    pub fn new(計測: &行数の計測, 判定: 行数の判定, 記録: Option<&行数の記録>) -> Self {
        Self {
            パス: 斜線で揃えたパス::new(計測.パス()),
            判定,
            数えた行数: 計測.数えた行数(),
            除いたマクロの本体の行数: 計測.除いたマクロの本体の行数(),
            状態: 記録.map_or(記録の状態::記録なし, |記録| 記録.状態を決める(計測.数えた行数())),
            記録した行数: 記録.map(行数の記録::記録した行数),
        }
    }

    pub const fn 状態(&self) -> 記録の状態 {
        self.状態
    }

    pub fn 並びの鍵(&self) -> 並びの鍵 {
        match self.判定 {
            行数の判定::段(段) => 並びの鍵::new(表示の群::行数, 段, self.状態, self.パス.to_string()),
            行数の判定::宣言的データリテラル => 並びの鍵::new(表示の群::宣言的データリテラル, 判定の段::A判定, self.状態, self.パス.to_string()),
        }
    }
}

impl fmt::Display for 行数の注意 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let 判定 = match self.判定 {
            行数の判定::段(段) => 段.to_string(),
            行数の判定::宣言的データリテラル => "宣言的データリテラル".to_string(),
        };
        let 除いた行 = if self.除いたマクロの本体の行数 > 0 { format!("(Graphiteのマクロの本体{}行を除く)", self.除いたマクロの本体の行数) } else { String::new() };
        let 状態 = match self.記録した行数 {
            Some(記録した行数) => format!("{}(記録は{記録した行数}行)", self.状態),
            None => self.状態.to_string(),
        };
        write!(f, "注意 行数 {判定} {}行{除いた行} {状態}: {}", self.数えた行数, self.パス)
    }
}
