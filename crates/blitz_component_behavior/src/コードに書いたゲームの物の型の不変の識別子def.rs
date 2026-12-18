//! @explain コードに書いたゲームの物の型の不変の識別子: ゲームのコードが derive の属性 `#[不変の識別子("…")]` で書く、ゲームの物の型の struct の名前を変えても変わらない文字列。
//! 目録のクレートの `ゲームの物の型の不変の識別子` と同じ文字列を持つ。あちらはファイルから読んだ文字列を所有し、こちらはコードに書いた文字列を借りるだけなので、名前を分けた。配布するゲームに入るので、目録のクレートの型を使わずにこのクレートに置く。

use blitz_design::{MEntityIdentifier, MValueObject, M不変Data};

/// @contract コードに書いたゲームの物の型の不変の識別子とは、ゲームの物の型の struct の名前を変えても変わらない、1文字以上の文字列のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct コードに書いたゲームの物の型の不変の識別子(&'static str);

impl M不変Data for コードに書いたゲームの物の型の不変の識別子 {}
impl MValueObject for コードに書いたゲームの物の型の不変の識別子 {}
impl MEntityIdentifier for コードに書いたゲームの物の型の不変の識別子 {}

impl コードに書いたゲームの物の型の不変の識別子 {
    /// @contract コードに書いた文字列から作る。空の文字列は derive の属性の書き誤りであり、定数として評価するときに止まる。
    pub const fn from文字列(文字列: &'static str) -> Self {
        assert!(!文字列.is_empty(), "コードに書いたゲームの物の型の不変の識別子は1文字以上でなければならない");
        Self(文字列)
    }

    pub const fn as文字列(&self) -> &'static str {
        self.0
    }
}
