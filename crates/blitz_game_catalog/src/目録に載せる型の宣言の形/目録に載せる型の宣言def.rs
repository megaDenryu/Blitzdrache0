//! @explain @contract 目録に載せる型の宣言: derive が書く、ゲームの物の型・ゲームのコンポーネント・trait のいずれか1つの宣言。記述にならない宣言を断るのは、目録に載せる型の一覧が記述へ変えるときである。

use blitz_design::{MValueObject, M不変Data};

use crate::{ゲームのコンポーネントの宣言, ゲームの物のtraitの宣言, ゲームの物の型の宣言};

/// @proof 目録に載せる型の宣言とは、derive が書いた、ゲームの物の型・ゲームのコンポーネント・trait のいずれか1つの、検査する前の宣言のことである。
#[derive(Debug, Clone, PartialEq)]
pub enum 目録に載せる型の宣言 {
    /// @explain 差し込み口の条件に選べる trait の宣言。
    ゲームの物のtrait(ゲームの物のtraitの宣言),
    ゲームの物の型(ゲームの物の型の宣言),
    ゲームのコンポーネント(ゲームのコンポーネントの宣言),
}

impl M不変Data for 目録に載せる型の宣言 {}
impl MValueObject for 目録に載せる型の宣言 {}
