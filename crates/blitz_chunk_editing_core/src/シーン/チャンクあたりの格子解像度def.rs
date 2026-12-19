//! @explain @contract @purpose 世界の区画割りが1つのチャンクの1辺を区切る升目の数。
//! 2の冪に限るのは、格子間隔(チャンクの1辺÷格子解像度)を倍精度で正確に表し、世界の格子点の位置をチャンクの格子点の範囲から測っても1チャンクの格子で測ったのとビット単位で同じ値にするためである。

use blitz_design::{MValueObject, M不変Data};

use crate::世界の区画割りの生成Error;

/// @explain @contract チャンクあたりの格子解像度とは、1つのチャンクの1辺を区切る升目の数のことであり、2の冪である。チャンクの1辺の格子点の数は、これに1を足した数である。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct チャンクあたりの格子解像度(u16);

impl M不変Data for チャンクあたりの格子解像度 {}
impl MValueObject for チャンクあたりの格子解像度 {}

impl チャンクあたりの格子解像度 {
    /// @explain 升目の数が2の冪であることを検査して作る。
    pub fn try_new(升目の数: u16) -> Result<Self, 世界の区画割りの生成Error> {
        if !升目の数.is_power_of_two() {
            return Err(世界の区画割りの生成Error::格子解像度が2の冪でない { 升目の数 });
        }
        Ok(Self(升目の数))
    }

    /// @explain 1辺の升目の数。保存の形へ書く境界で使う。
    pub fn 升目の数(&self) -> u16 {
        self.0
    }
}
