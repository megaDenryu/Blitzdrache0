//! 倍精度の参照計算の行ごとの許容差 δ_i を1本の固有の向きへ積み上げた量 δ_k(試験と計器の専用)。
//! 単精度の`固有の向きへの許容差の射影`と同じ量を倍精度で持つ。いまの計器はこの量を報告の行へ書き出すだけである。
//! 生の数から作るのは、固有分解が求めた値を内訳へ写す境界だけである。
//! 参照: `_doc/設計/剛体の状態と接触.md`「判断13: 静止摩擦は錨からの接線変位を零へ戻す位置拘束であり、クーロン円錐の内側でだけ効く」

#![cfg(test)]

use std::fmt;

/// 倍精度の参照計算の行ごとの許容差を1本の固有の向きへ積み上げた量。
#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(transparent)]
pub(in crate::contact) struct 倍精度の固有の向きへの許容差の射影(f64);

impl 倍精度の固有の向きへの許容差の射影 {
    /// 固有分解が求めた射影を包む。
    pub(in crate::contact) fn 分解の値から生成する(値: f64) -> Self {
        Self(値)
    }
}

/// 計器が報告の行へ書き出す形。生の数の書式をそのまま使う。
impl fmt::LowerExp for 倍精度の固有の向きへの許容差の射影 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::LowerExp::fmt(&self.0, f)
    }
}
