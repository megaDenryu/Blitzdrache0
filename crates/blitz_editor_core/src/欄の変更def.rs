//! @explain @contract 欄の変更: 利用者がインスペクターの1つの欄で確定した新しい値と、その欄の識別子の組。層4が作り、層5がコマンドへ変える。
//! 欄の識別子の中身は層5が決め、この層と層4は中身を知らない。

use blitz_design::{MValueObject, M不変Data};

use crate::欄の値;

#[derive(Debug, Clone, PartialEq)]
pub struct 欄の変更<欄の識別子> {
    識別子: 欄の識別子,
    新しい値: 欄の値,
}

impl<欄の識別子: M不変Data> M不変Data for 欄の変更<欄の識別子> {}
impl<欄の識別子: MValueObject> MValueObject for 欄の変更<欄の識別子> {}

impl<欄の識別子> 欄の変更<欄の識別子> {
    pub fn from識別子と新しい値(識別子: 欄の識別子, 新しい値: 欄の値) -> Self {
        Self { 識別子, 新しい値 }
    }

    pub fn 識別子(&self) -> &欄の識別子 {
        &self.識別子
    }

    pub fn 新しい値(&self) -> &欄の値 {
        &self.新しい値
    }

    /// @explain 変更を使い切って、所有権ごと取り出した欄の識別子と新しい値。種類をまたぐ欄の識別子を分岐で分け、種類ごとの欄の識別子の変更へ作り直すときに使う。
    pub fn into識別子と新しい値(self) -> (欄の識別子, 欄の値) {
        (self.識別子, self.新しい値)
    }
}
