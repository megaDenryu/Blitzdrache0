//! ゲームの物の型の不変の識別子: ゲームのコードが derive の属性で書く、ゲームの物の型の struct の名前を変えても変わらない文字列。
//! 目録のクレートの同じ名前の型と同じ文字列を持つ。こちらはコードに書いた文字列を借りるだけであり、ファイルから読まない。配布するゲームに入るので、目録のクレートの型を使わずにこのクレートに置く。

use blitz_design::{MEntityIdentifier, MValueObject, M不変Data};

/// ゲームの物の型の不変の識別子とは、ゲームの物の型の struct の名前を変えても変わらない、1文字以上の文字列のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ゲームの物の型の不変の識別子(&'static str);

impl M不変Data for ゲームの物の型の不変の識別子 {}
impl MValueObject for ゲームの物の型の不変の識別子 {}
impl MEntityIdentifier for ゲームの物の型の不変の識別子 {}

impl ゲームの物の型の不変の識別子 {
    /// コードに書いた文字列から作る。空の文字列は derive の属性の書き誤りであり、定数として評価するときに止まる。
    pub const fn from文字列(文字列: &'static str) -> Self {
        assert!(!文字列.is_empty(), "ゲームの物の型の不変の識別子は1文字以上でなければならない");
        Self(文字列)
    }

    /// 識別子の文字列。
    pub const fn as文字列(&self) -> &'static str {
        self.0
    }
}
