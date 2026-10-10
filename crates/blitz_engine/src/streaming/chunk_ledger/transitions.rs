//! 非同期CPU準備、フレーム境界の常駐化、GPU完了後の解除を検証する。

use super::チャンク台帳;
use crate::チャンク座標;

use crate::streaming::{
    chunk_diff::{GPU転送完了結果, 準備完了結果},
    chunk_state::チャンク状態,
    ledger_error::チャンク台帳の更新Error,
};

impl チャンク台帳 {
    pub fn try_読込を開始する(&mut self, 座標: チャンク座標) -> Result<(), チャンク台帳の更新Error> {
        self.try_状態を変更する(座標, チャンク状態::読込待ち, チャンク状態::読込中)
    }

    /// `ram実測バイト数`は読込器が返した`チャンク読込成果`の読込バイト数であり、読込前の見積をここで実測へ置き換える。
    pub fn try_apply準備完了(&mut self, 座標: チャンク座標, ram実測バイト数: u64) -> Result<準備完了結果, チャンク台帳の更新Error> {
        let 記録 = *self.登録一覧.get(&座標).ok_or(チャンク台帳の更新Error::未登録(座標))?;
        if 記録.状態 != チャンク状態::読込中 {
            return Err(チャンク台帳の更新Error::状態遷移不正 { 座標, 実際: 記録.状態 });
        }
        if !記録.必要 {
            self.登録一覧.remove(&座標);
            return Ok(準備完了結果::CPUデータ破棄);
        }
        self.try_状態を変更する(座標, チャンク状態::読込中, チャンク状態::準備済み)?;
        let 記録 = self.登録一覧.get_mut(&座標).ok_or(チャンク台帳の更新Error::未登録(座標))?;
        記録.メモリ量.ramバイト数 = ram実測バイト数;
        Ok(準備完了結果::GPU転送待ち)
    }

    pub fn try_フレーム境界で常駐化する(&mut self, 座標: チャンク座標) -> Result<(), チャンク台帳の更新Error> {
        self.try_状態を変更する(座標, チャンク状態::フレーム反映待ち, チャンク状態::常駐)
    }

    pub fn try_gpu転送を開始する(&mut self, 座標: チャンク座標) -> Result<(), チャンク台帳の更新Error> {
        self.try_状態を変更する(座標, チャンク状態::準備済み, チャンク状態::GPU転送中)
    }

    pub fn try_apply_gpu転送完了(&mut self, 座標: チャンク座標) -> Result<GPU転送完了結果, チャンク台帳の更新Error> {
        let 記録 = self.登録一覧.get_mut(&座標).ok_or(チャンク台帳の更新Error::未登録(座標))?;
        if 記録.状態 != チャンク状態::GPU転送中 {
            return Err(チャンク台帳の更新Error::状態遷移不正 { 座標, 実際: 記録.状態 });
        }
        if 記録.必要 {
            記録.状態 = チャンク状態::フレーム反映待ち;
            Ok(GPU転送完了結果::フレーム反映待ち)
        } else {
            記録.状態 = チャンク状態::解除待ち;
            Ok(GPU転送完了結果::GPU資源解除待ち)
        }
    }

    pub fn try_gpu使用完了後に解除する(&mut self, 座標: チャンク座標) -> Result<(), チャンク台帳の更新Error> {
        let 状態 = self.状態を参照する(座標).ok_or(チャンク台帳の更新Error::未登録(座標))?;
        if 状態 != チャンク状態::解除待ち {
            return Err(チャンク台帳の更新Error::状態遷移不正 { 座標, 実際: 状態 });
        }
        self.登録一覧.remove(&座標);
        Ok(())
    }

    /// 退避も常駐から解除待ちへの前進をこの検査つきの経路で行うため、同じ台帳の中では公開する。
    pub(super) fn try_状態を変更する(&mut self, 座標: チャンク座標, 期待: チャンク状態, 次: チャンク状態) -> Result<(), チャンク台帳の更新Error> {
        let 記録 = self.登録一覧.get_mut(&座標).ok_or(チャンク台帳の更新Error::未登録(座標))?;
        if 記録.状態 != 期待 || !記録.必要 {
            return Err(チャンク台帳の更新Error::状態遷移不正 { 座標, 実際: 記録.状態 });
        }
        記録.状態 = 次;
        Ok(())
    }
}
