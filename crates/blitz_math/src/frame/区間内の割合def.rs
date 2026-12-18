//! @purpose 区間内の割合。2つのキーフレームの間の区間で、始まりを0、終わりを1としたときの位置を、無次元の値として持つ。
//!
//! 値の型にするのは、補間の式が受け取る割合の値域(0以上1以下)を作る時点で保証し、式の中で範囲の外を扱わずに済ませるためである。

use super::区間内の割合の生成error::区間内の割合の生成Error;

/// @contract 区間の始まりを0、終わりを1としたときの位置。
/// 不変条件: 有限で、0以上1以下である。
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
#[repr(transparent)]
pub struct 区間内の割合(f32);

impl 区間内の割合 {
    pub fn try_new(値: f32) -> Result<Self, 区間内の割合の生成Error> {
        if !値.is_finite() {
            return Err(区間内の割合の生成Error::非有限値 { 値 });
        }
        if !(0.0..=1.0).contains(&値) {
            return Err(区間内の割合の生成Error::範囲外 { 値 });
        }
        Ok(Self(値))
    }

    /// @contract 境界向けの生値。補間の式と、書き出した形を実行用の形へ写す処理が使う。
    pub fn 値(&self) -> f32 {
        self.0
    }
}
