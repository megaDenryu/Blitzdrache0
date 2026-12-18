//! @explain 非同期CPU準備、フレーム境界の常駐化、GPU完了後の解除、退避の適用を検査する。検査は項目が持ち、ここは座標から項目を借りて渡し、項目の取り除きだけを行う。

use super::{チャンク台帳, チャンク台帳の項目};
use crate::チャンク座標;

use crate::streaming::{
    チャンク台帳の更新error::チャンク台帳の更新Error,
    チャンク状態def::チャンク状態,
    チャンク集合差分def::{GPU転送完了結果, 準備完了結果},
};

impl チャンク台帳 {
    pub fn try_読込を開始する(&mut self, 座標: チャンク座標) -> Result<(), チャンク台帳の更新Error> {
        self.try_項目mut(座標)?.try_状態を進める(チャンク状態::読込待ち, チャンク状態::読込中)
    }

    /// @explain `ram実測バイト数`は読込器が返した`チャンク読込成果`の読込バイト数であり、読込前の見積をここで実測へ置き換える。
    pub fn try_apply準備完了(&mut self, 座標: チャンク座標, ram実測バイト数: u64) -> Result<準備完了結果, チャンク台帳の更新Error> {
        let 結果 = self.try_項目mut(座標)?.try_準備完了を反映する(ram実測バイト数)?;
        if 結果 == 準備完了結果::CPUデータ破棄 {
            self.登録map.remove(&座標);
        }
        Ok(結果)
    }

    pub fn try_フレーム境界で常駐化する(&mut self, 座標: チャンク座標) -> Result<(), チャンク台帳の更新Error> {
        self.try_項目mut(座標)?.try_状態を進める(チャンク状態::フレーム反映待ち, チャンク状態::常駐)
    }

    pub fn try_gpu転送を開始する(&mut self, 座標: チャンク座標) -> Result<(), チャンク台帳の更新Error> {
        self.try_項目mut(座標)?.try_状態を進める(チャンク状態::準備済み, チャンク状態::GPU転送中)
    }

    pub fn try_apply_gpu転送完了(&mut self, 座標: チャンク座標) -> Result<GPU転送完了結果, チャンク台帳の更新Error> {
        self.try_項目mut(座標)?.try_gpu転送完了を反映する()
    }

    pub fn try_gpu使用完了後に解除する(&mut self, 座標: チャンク座標) -> Result<(), チャンク台帳の更新Error> {
        self.try_項目mut(座標)?.check解除待ち()?;
        self.登録map.remove(&座標);
        Ok(())
    }

    /// @explain @contract 計画した座標を常駐から解除待ちへ進める。解除待ちは前の状態へ戻らないため、退避したチャンクが次のフレームで常駐へ戻ることはない。
    pub fn try_apply退避(&mut self, 計画: &[チャンク座標]) -> Result<(), チャンク台帳の更新Error> {
        for 座標 in 計画 {
            self.try_項目mut(*座標)?.try_状態を進める(チャンク状態::常駐, チャンク状態::解除待ち)?;
        }
        Ok(())
    }

    fn try_項目mut(&mut self, 座標: チャンク座標) -> Result<&mut チャンク台帳の項目, チャンク台帳の更新Error> {
        self.登録map.get_mut(&座標).ok_or(チャンク台帳の更新Error::未登録(座標))
    }
}
