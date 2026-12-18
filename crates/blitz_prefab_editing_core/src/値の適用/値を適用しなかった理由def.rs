//! @explain 値を適用しなかった理由: 入ってくる値か、インスタンスが持つ値を、プレハブに適用しなかった理由。

use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum 値を適用しなかった理由 {
    宣言が無い,
    /// @contract 値の種類が、宣言の許す範囲の種類か、宣言の対象が受け取れる形と合わない。
    種類が合わない,
    /// @contract 差し込み口の値で、インスタンスの実際の参照先が、値を入れた先のプレハブと違う。
    差し込み口で参照先が替わった,
}

impl M不変Data for 値を適用しなかった理由 {}
impl MValueObject for 値を適用しなかった理由 {}
