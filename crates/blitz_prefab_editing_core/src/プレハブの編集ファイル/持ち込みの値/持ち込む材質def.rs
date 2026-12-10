//! 持ち込む材質: 部分木を持ち込むコマンドが、材質Mapへ足す材質1つ。

use blitz_design::{MValueObject, M不変Data};
use blitz_model_editing_core::{材質, 材質の識別子};

/// 持ち込む材質とは、材質Mapへ足す材質1つの、識別子と値の組のことである。識別子は、足す順に、材質Mapが次に発行する材質の識別子から1つずつ続く連番でなければならない。基本色の画像は、プレハブにすでにある画像か、同じコマンドが足す画像でなければならない。
#[derive(Debug, Clone, PartialEq)]
pub struct 持ち込む材質 {
    識別子: 材質の識別子,
    値: 材質,
}

impl M不変Data for 持ち込む材質 {}
impl MValueObject for 持ち込む材質 {}

impl 持ち込む材質 {
    /// 識別子と値から作る。
    pub fn from識別子と値(識別子: 材質の識別子, 値: 材質) -> Self {
        Self { 識別子, 値 }
    }

    /// 材質Mapでの識別子。
    pub fn 識別子(&self) -> 材質の識別子 {
        self.識別子
    }

    /// 材質の値。
    pub fn 値(&self) -> &材質 {
        &self.値
    }
}
