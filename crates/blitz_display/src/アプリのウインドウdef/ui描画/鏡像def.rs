//! @explain @purpose 鏡像は1枚の UI テクスチャの全体像を持ち、部分の差分を画像内へ書き込む。画像の差分から描画用の更新を作るテクスチャミラーとは、画像そのものを保持する責務を分ける。

use super::画像の寸法def::画像の寸法;
use super::画像の部分更新def::{画像の書き込み位置, 画像の部分更新};

// @explain 部分の差分を鏡像へ書き込めなかった理由。
#[derive(Debug)]
pub(super) enum 部分更新の書き込みError {
    画像の外へはみ出す {
        位置: 画像の書き込み位置, 部分の寸法: 画像の寸法, 元の寸法: 画像の寸法
    }, // 位置から部分の寸法の領域が、鏡像の画像(元の寸法)の外へはみ出す
}

pub(super) struct 鏡像 {
    寸法: 画像の寸法,
    rgba8: Vec<u8>,
}

impl 鏡像 {
    pub(super) fn from全体の画像(画像: 画像の部分更新) -> Self {
        Self {
            寸法: 画像.寸法(), rgba8: 画像.into画素()
        }
    }

    pub(super) fn 寸法(&self) -> 画像の寸法 {
        self.寸法
    }

    // @explain @contract このメソッドは、指定した位置を左上とし部分更新の寸法ぶんの領域が鏡像の中に収まるときだけ、画素を書き込む。収まらなければ、鏡像の内容を変えない。
    pub(super) fn try_部分更新を書き込む(&mut self, 位置: 画像の書き込み位置, 部分更新: &画像の部分更新) -> Result<(), 部分更新の書き込みError> {
        let [パッチ幅, パッチ高さ] = 部分更新.寸法().画素数();
        let [幅, 高さ] = self.寸法.画素数();
        let [x, y] = 位置.位置();
        let 横に収まるか = x.checked_add(パッチ幅).is_some_and(|右端| 右端 <= 幅);
        let 縦に収まるか = y.checked_add(パッチ高さ).is_some_and(|下端| 下端 <= 高さ);
        if !(横に収まるか && 縦に収まるか) {
            return Err(部分更新の書き込みError::画像の外へはみ出す {
                位置,
                部分の寸法: 部分更新.寸法(),
                元の寸法: self.寸法,
            });
        }
        for 行 in 0..パッチ高さ {
            let 全体開始位置 = ((y + 行) * 幅 + x) * 4;
            let パッチ開始位置 = 行 * パッチ幅 * 4;
            self.rgba8[全体開始位置..全体開始位置 + パッチ幅 * 4].copy_from_slice(&部分更新.rgba8()[パッチ開始位置..パッチ開始位置 + パッチ幅 * 4]);
        }
        Ok(())
    }

    pub(super) fn try_uiテクスチャ素材を作る(&self) -> Result<blitz_render::UIテクスチャ素材, blitz_render::UIテクスチャ素材の生成Error> {
        self.寸法.try_画素からuiテクスチャ素材を作る(self.rgba8.clone())
    }
}
