//! @explain 子の茎の出し方。

use blitz_design::{MValueObject, M不変Data};

use super::割合の点;
use crate::幾何::角;

/// @explain @contract 終点を指す出し方とは、子の茎の先を、パネルの中の決まった点で指す出し方のことである。JS の茎の定義の `終点`・`先端の向き`・`曲がり` に当たる。
/// 先端の向きを省くと、始点から終点へのまっすぐの向きに曲がりを足した向きになる。曲がりの既定は0.25ラジアンである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 終点を指す出し方 {
    終点: 割合の点,
    先端の向き: Option<角>,
    曲がり: Option<角>,
}

impl M不変Data for 終点を指す出し方 {}
impl MValueObject for 終点を指す出し方 {}

impl 終点を指す出し方 {
    pub const fn from終点(終点: 割合の点) -> Self {
        Self {
            終点, 先端の向き: None, 曲がり: None
        }
    }

    #[must_use]
    pub const fn with先端の向き(&self, 先端の向き: 角) -> Self {
        Self {
            先端の向き: Some(先端の向き), ..*self
        }
    }

    /// @explain 曲がり(まっすぐの向きから先端の向きを回す角)を決めた出し方。
    #[must_use]
    pub const fn with曲がり(&self, 曲がり: 角) -> Self {
        Self { 曲がり: Some(曲がり), ..*self }
    }

    pub const fn 終点(&self) -> 割合の点 {
        self.終点
    }

    /// @explain 先端の向き。JS の `定義.先端の向き ?? まっすぐの向き + (定義.曲がり ?? 0.25)` に当たる。
    pub fn calc先端の向き(&self, まっすぐの向き: 角) -> 角 {
        self.先端の向き.unwrap_or_else(|| まっすぐの向き + self.曲がり.unwrap_or(角::fromラジアン(0.25)))
    }
}

/// @explain @contract 長さと向きで指す出し方とは、子の茎の先を、付け根からの長さと親の茎の接線からの角度で指す出し方のことである。JS の茎の定義の `柄の長さ`・`相対の向き`・`曲がり` に当たる。曲がりの既定は0である。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 長さと向きで指す出し方 {
    柄の長さ: f64,
    相対の向き: 角,
    曲がり: Option<角>,
}

impl M不変Data for 長さと向きで指す出し方 {}
impl MValueObject for 長さと向きで指す出し方 {}

impl 長さと向きで指す出し方 {
    /// @explain 基準の長さに対する柄の長さと、親の茎の接線からの角度から作る。
    pub const fn from柄の長さと相対の向き(柄の長さ: f64, 相対の向き: 角) -> Self {
        Self {
            柄の長さ, 相対の向き, 曲がり: None
        }
    }

    /// @explain 曲がり(出る向きから先端の向きを回す角)を決めた出し方。
    #[must_use]
    pub const fn with曲がり(&self, 曲がり: 角) -> Self {
        Self { 曲がり: Some(曲がり), ..*self }
    }

    /// @explain 基準の長さに対する柄の長さ。
    pub const fn 柄の長さ(&self) -> f64 {
        self.柄の長さ
    }

    /// @explain 親の茎の接線からの角度。
    pub const fn 相対の向き(&self) -> 角 {
        self.相対の向き
    }

    /// @explain 先端の向き。JS の `出る向き + (定義.曲がり ?? 0)` に当たる。
    pub fn calc先端の向き(&self, 出る向き: 角) -> 角 {
        出る向き + self.曲がり.unwrap_or(角::fromラジアン(0.0))
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum 子の茎の出し方 {
    /// @explain パネルの中の決まった点で指す。
    終点を指す(終点を指す出し方),
    /// @explain 付け根からの長さと親の接線からの角度で指す。
    長さと向きで指す(長さと向きで指す出し方),
}

impl M不変Data for 子の茎の出し方 {}
impl MValueObject for 子の茎の出し方 {}
