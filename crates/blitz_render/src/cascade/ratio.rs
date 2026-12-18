//! @explain @purpose @contract 分割の混ぜ方と距離区分の重なりを表す2つの比率の値オブジェクト。どちらも0から1の範囲に意味の制約を持つため、
//! 生のf32ではなく、生成時に範囲を確認する型で持つ。保持する値は内包する1つの比率だけである。

use crate::error::多段設定の生成Error;

/// @explain 一様分割と対数分割の混ぜ方。0で一様分割、1で対数分割になる。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 実用分割混合率(f32);

impl 実用分割混合率 {
    pub fn try_new(値: f32) -> Result<Self, 多段設定の生成Error> {
        if !値.is_finite() || !(0.0..=1.0).contains(&値) {
            return Err(多段設定の生成Error::混合率不正);
        }
        Ok(Self(値))
    }

    pub fn 値(self) -> f32 {
        self.0
    }
}

/// @explain 隣り合う距離区分が重なる割合。手前の距離区分の深度幅に対する比で表し、その幅ぶん次の距離区分が近側へ伸びる。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 距離区分の重なり率(f32);

impl 距離区分の重なり率 {
    pub fn try_new(値: f32) -> Result<Self, 多段設定の生成Error> {
        if !値.is_finite() || !(0.05..=0.10).contains(&値) {
            return Err(多段設定の生成Error::重なり率不正);
        }
        Ok(Self(値))
    }

    pub(super) fn 値(self) -> f32 {
        self.0
    }
}

impl Default for 実用分割混合率 {
    /// @see 設計正本が初期値として定めた0.6。
    fn default() -> Self {
        Self(0.6)
    }
}

impl Default for 距離区分の重なり率 {
    /// @see @contract 設計正本が定めた5パーセントから10パーセントの範囲の中央付近。
    fn default() -> Self {
        Self(0.07)
    }
}
