//! 非同期CPU準備、フレーム境界の常駐化、GPU完了後の解除、退避の適用を検証する。検査は記録が持ち、ここは座標から記録を借りて渡し、記録の取り除きだけを行う。

use std::collections::HashMap;

use super::{チャンク台帳, チャンク記録};
use crate::チャンク座標;

use crate::streaming::{
    チャンク台帳の更新errordef::チャンク台帳の更新Error,
    チャンク状態def::チャンク状態,
    チャンク集合差分def::{GPU転送完了結果, 準備完了結果},
};

impl チャンク台帳 {
    pub fn try_読込を開始する(&mut self, 座標: チャンク座標) -> Result<(), チャンク台帳の更新Error> {
        try_借りる(&mut self.登録一覧, 座標)?.try_段階を進める(チャンク状態::読込待ち, チャンク状態::読込中)
    }

    /// `ram実測バイト数`は読込器が返した`チャンク読込成果`の読込バイト数であり、読込前の見積をここで実測へ置き換える。
    pub fn try_apply準備完了(&mut self, 座標: チャンク座標, ram実測バイト数: u64) -> Result<準備完了結果, チャンク台帳の更新Error> {
        let 結果 = try_借りる(&mut self.登録一覧, 座標)?.try_準備完了を反映する(ram実測バイト数)?;
        if 結果 == 準備完了結果::CPUデータ破棄 {
            self.登録一覧.remove(&座標);
        }
        Ok(結果)
    }

    pub fn try_フレーム境界で常駐化する(&mut self, 座標: チャンク座標) -> Result<(), チャンク台帳の更新Error> {
        try_借りる(&mut self.登録一覧, 座標)?.try_段階を進める(チャンク状態::フレーム反映待ち, チャンク状態::常駐)
    }

    pub fn try_gpu転送を開始する(&mut self, 座標: チャンク座標) -> Result<(), チャンク台帳の更新Error> {
        try_借りる(&mut self.登録一覧, 座標)?.try_段階を進める(チャンク状態::準備済み, チャンク状態::GPU転送中)
    }

    pub fn try_apply_gpu転送完了(&mut self, 座標: チャンク座標) -> Result<GPU転送完了結果, チャンク台帳の更新Error> {
        try_借りる(&mut self.登録一覧, 座標)?.try_GPU転送完了を反映する()
    }

    pub fn try_gpu使用完了後に解除する(&mut self, 座標: チャンク座標) -> Result<(), チャンク台帳の更新Error> {
        try_借りる(&mut self.登録一覧, 座標)?.try_解除待ちか確かめる()?;
        self.登録一覧.remove(&座標);
        Ok(())
    }

    /// 計画した座標を常駐から解除待ちへ進める。解除待ちは前の段階へ戻らないため、退避したチャンクが次のフレームで常駐へ戻ることはない。
    pub fn try_apply退避(&mut self, 計画: &[チャンク座標]) -> Result<(), チャンク台帳の更新Error> {
        for 座標 in 計画 {
            try_借りる(&mut self.登録一覧, *座標)?.try_段階を進める(チャンク状態::常駐, チャンク状態::解除待ち)?;
        }
        Ok(())
    }
}

fn try_借りる(登録一覧: &mut HashMap<チャンク座標, チャンク記録>, 座標: チャンク座標) -> Result<&mut チャンク記録, チャンク台帳の更新Error> {
    登録一覧.get_mut(&座標).ok_or(チャンク台帳の更新Error::未登録(座標))
}
