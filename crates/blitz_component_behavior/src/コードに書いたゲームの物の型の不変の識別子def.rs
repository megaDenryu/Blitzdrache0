//! コードに書いたゲームの物の型の不変の識別子: struct の型名を変えても変わらないよう、ゲームのコードが derive の属性 `#[不変の識別子("…")]` で指定する文字列。
//! 目録クレートの `ゲームの物の型の不変の識別子` と同じ文字列を持つ。あちらはファイルから読んだ文字列を所有し、こちらはコードに書いた文字列を参照するだけなので型名を分けた。配布するゲームに含まれるため、目録クレートの型は使わずこのクレートに置く。

use blitz_design::{MEntityIdentifier, MValueObject, M不変Data};

/// コードに書いたゲームの物の型の不変の識別子とは、ゲームの物の型の struct 名を変えても変わらない1文字以上の文字列のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct コードに書いたゲームの物の型の不変の識別子(&'static str);

impl M不変Data for コードに書いたゲームの物の型の不変の識別子 {}
impl MValueObject for コードに書いたゲームの物の型の不変の識別子 {}
impl MEntityIdentifier for コードに書いたゲームの物の型の不変の識別子 {}

impl コードに書いたゲームの物の型の不変の識別子 {
    /// コードに書いた文字列から作る。空文字列は derive 属性の書き誤りであり、定数評価時にエラーで止まる。
    pub const fn from文字列(文字列: &'static str) -> Self {
        assert!(!文字列.is_empty(), "コードに書いたゲームの物の型の不変の識別子は1文字以上でなければならない");
        Self(文字列)
    }

    /// 識別子の文字列。
    pub const fn as文字列(&self) -> &'static str {
        self.0
    }
}
