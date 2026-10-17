//! 欄の変更: 利用者がインスペクターの1つの欄で確定した新しい値と、その欄の識別子の組。層4が作り、層5がコマンドへ変える。
//! 欄の識別子の中身は層5が決め、この層と層4は中身を知らない。

use blitz_design::{MValueObject, M不変Data};

use crate::欄の値;

/// 欄の変更とは、どの欄の値を、どの新しい値にするかの組のことである。
#[derive(Debug, Clone, PartialEq)]
pub struct 欄の変更<欄の識別子> {
    識別子: 欄の識別子,
    新しい値: 欄の値,
}

impl<欄の識別子: Clone> M不変Data for 欄の変更<欄の識別子> {}
impl<欄の識別子: Clone + PartialEq> MValueObject for 欄の変更<欄の識別子> {}

impl<欄の識別子> 欄の変更<欄の識別子> {
    /// 欄の識別子と新しい値から作る。
    pub fn new(識別子: 欄の識別子, 新しい値: 欄の値) -> Self {
        Self { 識別子, 新しい値 }
    }

    /// 変える欄の識別子。
    pub fn 識別子(&self) -> &欄の識別子 {
        &self.識別子
    }

    /// 新しい値。
    pub fn 新しい値(&self) -> &欄の値 {
        &self.新しい値
    }
}
