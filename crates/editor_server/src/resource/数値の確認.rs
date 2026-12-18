//! @explain @contract @purpose @see 編集資源の各`check()`が使う、数値の不変条件を確認する純粋関数群。
//! 依存も副作用も持たないため自由関数として置く(CLAUDE.md「自由関数の許容2条件」(a))。

use super::検証error::資源の確認Error;

pub(super) fn check有限であること(フィールド名: &'static str, 値: f64) -> Result<(), 資源の確認Error> {
    if 値.is_finite() { Ok(()) } else { Err(資源の確認Error::有限数でない { フィールド名, 値 }) }
}

pub(super) fn check正の有限数であること(フィールド名: &'static str, 値: f64) -> Result<(), 資源の確認Error> {
    if 値.is_finite() && 値 > 0.0 {
        Ok(())
    } else {
        Err(資源の確認Error::正の有限数でない { フィールド名, 値 })
    }
}

pub(super) fn check非負の有限数であること(フィールド名: &'static str, 値: f64) -> Result<(), 資源の確認Error> {
    if 値.is_finite() && 値 >= 0.0 {
        Ok(())
    } else {
        Err(資源の確認Error::正の有限数でない { フィールド名, 値 })
    }
}

pub(super) fn check最小件数以上であること(フィールド名: &'static str, 値: u32, 最小件数: u32) -> Result<(), 資源の確認Error> {
    if 値 >= 最小件数 { Ok(()) } else { Err(資源の確認Error::最小件数を下回る { フィールド名, 値 }) }
}

pub(super) fn check整数が範囲内であること(フィールド名: &'static str, 値: i64, 最小: i64, 最大: i64) -> Result<(), 資源の確認Error> {
    if (最小..=最大).contains(&値) {
        Ok(())
    } else {
        Err(資源の確認Error::整数が範囲外 { フィールド名, 値, 最小, 最大 })
    }
}

/// @external @contract @purpose 非数(NaN)は最小との比較も最大との比較も成り立たないため、この検査が拒む。
pub(super) fn check小数が範囲内であること(フィールド名: &'static str, 値: f64, 最小: f64, 最大: f64) -> Result<(), 資源の確認Error> {
    if 値 >= 最小 && 値 <= 最大 {
        Ok(())
    } else {
        Err(資源の確認Error::小数が範囲外 { フィールド名, 値, 最小, 最大 })
    }
}
