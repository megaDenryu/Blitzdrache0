//! 画像の持ち込みの組み立て: 画像の材料の列を、持ち込む画像の列にする。画像の数の上限は、どの画像も復号する前に確かめる(決め8)。

use blitz_model_editing_core::{画像, 名前付きの画像Map};
use blitz_prefab_editing_core::持ち込む画像;

use crate::{取り込みのコマンドの生成Error, 識別子の起点, 画像の材料};

/// 画像の持ち込みの組み立てとは、プレハブが今持つ画像の数と、取り込む画像の材料の列と識別子の起点を持ち、持ち込む画像の列を作る値のことである。
pub(crate) struct 画像の持ち込みの組み立て<'a> {
    画像list: &'a [画像の材料],
    起点: 識別子の起点,
    今の画像の数: usize,
}

impl<'a> 画像の持ち込みの組み立て<'a> {
    /// 取り込む画像の材料の列と、識別子の起点と、プレハブが今持つ画像の数から作る。
    pub(crate) fn from画像listと起点と今の画像の数(画像list: &'a [画像の材料], 起点: 識別子の起点, 今の画像の数: usize) -> Self {
        Self { 画像list, 起点, 今の画像の数 }
    }

    /// 持ち込む画像の列を作る。画像の数が上限を超えれば、復号せずに断る。復号できない画像は、名前を添えて断る。
    pub(crate) fn try_組み立てる(&self) -> Result<Vec<持ち込む画像>, 取り込みのコマンドの生成Error> {
        self.try_画像の数を確かめる()?;
        self.画像list.iter().enumerate().map(|(添字, 材料)| self.try_持ち込む画像にする(添字, 材料)).collect()
    }

    fn try_画像の数を確かめる(&self) -> Result<(), 取り込みのコマンドの生成Error> {
        let 上限 = 名前付きの画像Map::画像の数の上限;
        if self.今の画像の数.saturating_add(self.画像list.len()) > 上限 {
            return Err(取り込みのコマンドの生成Error::画像が多すぎる { 今の数: self.今の画像の数, 足す数: self.画像list.len(), 上限 });
        }
        Ok(())
    }

    fn try_持ち込む画像にする(&self, 添字: usize, 材料: &画像の材料) -> Result<持ち込む画像, 取り込みのコマンドの生成Error> {
        let 中身 = 画像::try_from符号化したバイト列(材料.符号化したバイト列())
            .map_err(|理由| 取り込みのコマンドの生成Error::画像を復号できない { 画像名: 材料.名前().文字列().to_owned(), 理由 })?;
        Ok(持ち込む画像::from識別子と名前と中身(self.起点.try_calc画像の識別子(添字)?, 材料.名前().clone(), 中身))
    }
}
