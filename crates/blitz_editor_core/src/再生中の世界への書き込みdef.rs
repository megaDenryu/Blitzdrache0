//! @explain 再生中の世界への書き込み: 再生中の欄の識別子と、その欄の新しい欄の値の組。層4が `欄の変更<再生中の欄の識別子>` から作り、再生の層へ渡す。
//! 再生の層の実装が、次のゲームのフレームの初めに、世界実行の書き込みの命令へ変えてゲームへ適用する。

use blitz_design::{MValueObject, M不変Data};

use crate::{再生中の欄の識別子, 欄の値, 欄の変更};

#[derive(Debug, Clone, PartialEq)]
pub struct 再生中の世界への書き込み {
    識別子: 再生中の欄の識別子,
    新しい値: 欄の値,
}

impl M不変Data for 再生中の世界への書き込み {}
impl MValueObject for 再生中の世界への書き込み {}

impl 再生中の世界への書き込み {
    /// @explain 層4が確定した欄の変更から作る。
    pub fn from欄の変更(変更: 欄の変更<再生中の欄の識別子>) -> Self {
        let (識別子, 新しい値) = 変更.into識別子と新しい値();
        Self { 識別子, 新しい値 }
    }

    pub fn 識別子(&self) -> &再生中の欄の識別子 {
        &self.識別子
    }

    pub fn 新しい値(&self) -> &欄の値 {
        &self.新しい値
    }
}
