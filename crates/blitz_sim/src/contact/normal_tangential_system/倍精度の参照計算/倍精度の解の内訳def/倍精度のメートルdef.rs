//! 倍精度の参照計算が求めた長さ(試験と計器の専用)。行ごとの残差・行ごとの解けたと見なす許容差・残差のノルムを持つ。
//! 単精度の`メートル`と同じ次元の量を倍精度で持つ。永続世界の位置を持つ`大域メートル`と分けるのは、こちらが位置ではなく、
//! 参照計算の連立方程式の残差と許容差という長さだからである。
//! 参照: `_doc/設計/剛体の状態と接触.md`「判断13: 静止摩擦は錨からの接線変位を零へ戻す位置拘束であり、クーロン円錐の内側でだけ効く」

#![cfg(test)]

use std::fmt;

/// 倍精度の参照計算が求めた長さ。メートル単位である。
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
#[repr(transparent)]
pub(in crate::contact) struct 倍精度のメートル(f64);

impl 倍精度のメートル {
    /// 参照計算が求めた長さを包む。
    pub(in crate::contact) fn 参照計算の値から生成する(値: f64) -> Self {
        Self(値)
    }

    /// 零の長さ。行が無いときに表へ埋める値である。
    pub(in crate::contact) fn 零() -> Self {
        Self(0.0)
    }

    /// 生の数。倍精度の定数と比べる計器の境界だけが読む。
    pub(in crate::contact) fn 値(&self) -> f64 {
        self.0
    }
}

/// 計器が報告の行へ書き出す形。生の数の書式をそのまま使う。
impl fmt::LowerExp for 倍精度のメートル {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::LowerExp::fmt(&self.0, f)
    }
}
