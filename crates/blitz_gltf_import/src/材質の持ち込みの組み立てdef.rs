//! 材質の持ち込みの組み立て: 材質の材料の列を、持ち込む材質の列にする。基本色の画像の番号は、同じコマンドが足す画像の識別子にする。

use blitz_model_editing_core::材質;
use blitz_prefab_editing_core::持ち込む材質;

use crate::{取り込みのコマンドの生成Error, 識別子の起点, 材質の材料};

/// 材質の持ち込みの組み立てとは、取り込む材質の材料の列と識別子の起点を持ち、持ち込む材質の列を作る値のことである。
pub(crate) struct 材質の持ち込みの組み立て<'a> {
    材質list: &'a [材質の材料],
    起点: 識別子の起点,
}

impl<'a> 材質の持ち込みの組み立て<'a> {
    /// 取り込む材質の材料の列と、識別子の起点から作る。
    pub(crate) fn from材質listと起点(材質list: &'a [材質の材料], 起点: 識別子の起点) -> Self {
        Self { 材質list, 起点 }
    }

    /// 持ち込む材質の列を作る。識別子は、起点から材料の並びの順に連番で当てる。
    pub(crate) fn try_組み立てる(&self) -> Result<Vec<持ち込む材質>, 取り込みのコマンドの生成Error> {
        self.材質list.iter().enumerate().map(|(添字, 材料)| self.try_持ち込む材質にする(添字, 材料)).collect()
    }

    fn try_持ち込む材質にする(&self, 添字: usize, 材料: &材質の材料) -> Result<持ち込む材質, 取り込みのコマンドの生成Error> {
        let 基本色の画像 = 材料.基本色の画像().map(|番号| self.起点.try_calc画像の識別子(番号.添字())).transpose()?;
        let 値 = 材質::from名前(材料.名前().clone()).with基本色(材料.基本色()).with基本色の画像(基本色の画像).with粗さ(材料.粗さ()).with金属度(材料.金属度());
        Ok(持ち込む材質::from識別子と値(self.起点.try_calc材質の識別子(添字)?, 値))
    }
}
