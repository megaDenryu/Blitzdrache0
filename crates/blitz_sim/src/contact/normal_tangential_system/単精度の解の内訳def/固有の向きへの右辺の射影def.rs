//! 連立方程式の右辺 b を1本の固有の向き v_k へ射影した量 β_k = v_kᵀ b(単精度。試験と計器の専用)。
//! 擬似逆行列は |β_k| を同じ向きの許容差の射影 δ_k と比べ、δ_k 以下なら「右辺が許容差の内側」としてその向きを捨てる。
//! そのため、この型は`固有の向きへの許容差の射影`とだけ大小を比べられる。β_k を固有値 λ_k で割った値は、その向きだけを
//! 解いたときの乗数の増分であり、生の数で返す。
//! 生の数から作るのは、固有分解が求めた値を内訳へ写す境界だけである。
//! 参照: `_doc/設計/剛体の状態と接触.md`「判断13: 静止摩擦は錨からの接線変位を零へ戻す位置拘束であり、クーロン円錐の内側でだけ効く」

#![cfg(test)]

use std::cmp::Ordering;
use std::fmt;
use std::ops::Div;

use super::固有の向きへの許容差の射影def::固有の向きへの許容差の射影;
use super::連立方程式の固有値def::連立方程式の固有値;

/// 右辺を1本の固有の向きへ射影した量。符号を持つ。
#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(transparent)]
pub(in crate::contact) struct 固有の向きへの右辺の射影(f32);

impl 固有の向きへの右辺の射影 {
    /// 固有分解が求めた射影を包む。
    pub(in crate::contact) fn 分解の値から生成する(値: f32) -> Self {
        Self(値)
    }

    /// 符号を外した大きさ |β_k|。
    pub(in crate::contact) fn 大きさ(&self) -> Self {
        Self(self.0.abs())
    }

    /// |β_k| ÷ δ_k を倍精度で求めた比。δ_k が零なら |β_k| をそのまま返す(右辺が零のときだけ零である)。
    pub(in crate::contact) fn 許容差の射影に対する比(&self, 許容差: 固有の向きへの許容差の射影) -> f64 {
        if 許容差.値() > 0.0 { f64::from(self.0.abs()) / f64::from(許容差.値()) } else { f64::from(self.0.abs()) }
    }
}

/// その向きだけを解いたときの乗数の増分 β_k ÷ λ_k。
impl Div<連立方程式の固有値> for 固有の向きへの右辺の射影 {
    type Output = f32;

    fn div(self, 固有値: 連立方程式の固有値) -> f32 {
        self.0 / 固有値.値()
    }
}

/// 右辺の射影と許容差の射影は同じ尺度に載るため、等しさと大小を比べられる。
impl PartialEq<固有の向きへの許容差の射影> for 固有の向きへの右辺の射影 {
    fn eq(&self, 許容差: &固有の向きへの許容差の射影) -> bool {
        self.0 == 許容差.値()
    }
}

impl PartialOrd<固有の向きへの許容差の射影> for 固有の向きへの右辺の射影 {
    fn partial_cmp(&self, 許容差: &固有の向きへの許容差の射影) -> Option<Ordering> {
        self.0.partial_cmp(&許容差.値())
    }
}

/// 計器が報告の行へ書き出す形。生の数の書式をそのまま使う。
impl fmt::LowerExp for 固有の向きへの右辺の射影 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::LowerExp::fmt(&self.0, f)
    }
}
