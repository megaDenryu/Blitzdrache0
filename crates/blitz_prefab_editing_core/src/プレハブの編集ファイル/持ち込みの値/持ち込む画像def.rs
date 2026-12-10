//! 持ち込む画像: 部分木を持ち込むコマンドが、名前付きの画像Mapへ足す画像1枚。

use blitz_design::{MValueObject, M不変Data};
use blitz_model_editing_core::{画像, 画像の名前, 画像の識別子};

/// 持ち込む画像とは、名前付きの画像Mapへ足す画像1枚の、識別子・名前・中身の組のことである。識別子は、足す順に、名前付きの画像Mapが次に発行する画像の識別子から1つずつ続く連番でなければならない。
#[derive(Debug, Clone, PartialEq)]
pub struct 持ち込む画像 {
    識別子: 画像の識別子,
    名前: 画像の名前,
    中身: 画像,
}

impl M不変Data for 持ち込む画像 {}
impl MValueObject for 持ち込む画像 {}

impl 持ち込む画像 {
    /// 識別子と名前と中身から作る。
    pub fn from識別子と名前と中身(識別子: 画像の識別子, 名前: 画像の名前, 中身: 画像) -> Self {
        Self { 識別子, 名前, 中身 }
    }

    /// 名前付きの画像Mapでの識別子。
    pub fn 識別子(&self) -> 画像の識別子 {
        self.識別子
    }

    /// 画像の名前。
    pub fn 名前(&self) -> &画像の名前 {
        &self.名前
    }

    /// 画像の中身。
    pub fn 中身(&self) -> &画像 {
        &self.中身
    }
}
