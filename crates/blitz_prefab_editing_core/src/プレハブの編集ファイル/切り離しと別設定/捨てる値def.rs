//! @explain @purpose 捨てる値: インスタンスを切り離すときに、コピーへ反映できずに捨てる、置いた先の公開パラメータの値1つ。切り離しの確認の画面が、識別子と、参照先の宣言の名前(宣言が無ければ識別子だけ)で並べる。
//! 理由の列挙は、捨てる値の欄としてだけ使う小さな値なので、同じファイルに置く。

use blitz_design::{MValueObject, M不変Data};

use crate::{値を適用しなかった理由, 公開パラメータの識別子};

/// @explain 捨てる値とは、切り離すインスタンスが持つ公開パラメータの値のうち、コピーへ反映できない値1つの、識別子と理由の組のことである。識別子は、インスタンスの参照先が発行した番号である。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct 捨てる値 {
    識別子: 公開パラメータの識別子,
    理由: 捨てる値の理由,
}

impl M不変Data for 捨てる値 {}
impl MValueObject for 捨てる値 {}

/// @explain 捨てる値の理由とは、値を適用しなかった理由(宣言が無い・種類が合わない・差し込み口で参照先が替わった)か、宣言はあるが値を受け取る対象が参照先に無いかの別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum 捨てる値の理由 {
    適用しなかった(値を適用しなかった理由),
    /// @explain 宣言の対象のゲームオブジェクトかコンポーネントが参照先に無い。
    宣言の対象が無い,
}

impl M不変Data for 捨てる値の理由 {}
impl MValueObject for 捨てる値の理由 {}

impl 捨てる値 {
    pub(super) fn from識別子と理由(識別子: 公開パラメータの識別子, 理由: 捨てる値の理由) -> Self {
        Self { 識別子, 理由 }
    }

    pub fn 識別子(&self) -> 公開パラメータの識別子 {
        self.識別子
    }

    pub fn 理由(&self) -> 捨てる値の理由 {
        self.理由
    }
}
