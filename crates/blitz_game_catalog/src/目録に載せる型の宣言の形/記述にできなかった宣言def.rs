//! 記述にできなかった宣言: 目録に載せる型の一覧のうち、記述へ変えられなかった宣言1つの、Rust の型の名前と理由。書き出す実行ファイルが、どの型を直せばよいかを利用者へ示すために持つ。

use std::fmt;

use blitz_design::{MValueObject, M不変Data};

use crate::目録に載せる型の宣言の変換Error;

/// 記述にできなかった宣言とは、目録に載せる型の一覧のうち、記述へ変えられなかった宣言1つの、Rust の型の名前と理由の組のことである。
#[derive(Debug, Clone, PartialEq)]
pub struct 記述にできなかった宣言 {
    rustの型の名前: &'static str, // std::any::type_name が答えた名前
    理由: 目録に載せる型の宣言の変換Error,
}

impl M不変Data for 記述にできなかった宣言 {}
impl MValueObject for 記述にできなかった宣言 {}

impl 記述にできなかった宣言 {
    // 一覧が、変えられなかった型の名前と理由から作る。
    pub(super) fn from_rustの型の名前と理由(rustの型の名前: &'static str, 理由: 目録に載せる型の宣言の変換Error) -> Self {
        Self { rustの型の名前, 理由 }
    }

    /// 宣言を書いた Rust の型の名前。モジュールのパスを含む。
    pub fn rustの型の名前(&self) -> &'static str {
        self.rustの型の名前
    }

    /// 記述へ変えられなかった理由。
    pub fn 理由(&self) -> &目録に載せる型の宣言の変換Error {
        &self.理由
    }
}

impl fmt::Display for 記述にできなかった宣言 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.rustの型の名前, self.理由)
    }
}
