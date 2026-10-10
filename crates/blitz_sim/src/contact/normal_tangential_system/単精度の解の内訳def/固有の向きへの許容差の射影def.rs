//! 行ごとの許容差 δ_i を1本の固有の向きへ積み上げた量 δ_k(単精度。試験と計器の専用)。擬似逆行列は、右辺の射影
//! |β_k| がこの量以下の向きを「右辺が許容差の内側」として捨てる。右辺の射影と同じ尺度に載るため、その2つは比べてよい。
//! 単精度の解の内訳は、擬似逆行列が比べた側・受理の判定が比べる側・基準原点に相対な座標から導いた側の3つをこの型で持つ。
//! 生の数から作るのは、固有分解が求めた値を内訳へ写す境界だけである。
//! 参照: `_doc/設計/剛体の状態と接触.md`「判断13: 静止摩擦は錨からの接線変位を零へ戻す位置拘束であり、クーロン円錐の内側でだけ効く」

#![cfg(test)]

use std::fmt;

/// 行ごとの許容差を1本の固有の向きへ積み上げた量。
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
#[repr(transparent)]
pub(in crate::contact) struct 固有の向きへの許容差の射影(f32);

impl 固有の向きへの許容差の射影 {
    /// 固有分解が求めた射影を包む。
    pub(in crate::contact) fn 分解の値から生成する(値: f32) -> Self {
        Self(値)
    }

    /// 生の数。右辺の射影との比を求める境界だけが読む。
    pub(in crate::contact) fn 値(&self) -> f32 {
        self.0
    }
}

/// 計器が報告の行へ書き出す形。生の数の書式をそのまま使う。
impl fmt::LowerExp for 固有の向きへの許容差の射影 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::LowerExp::fmt(&self.0, f)
    }
}
