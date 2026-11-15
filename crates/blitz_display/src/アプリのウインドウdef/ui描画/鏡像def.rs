//! 鏡像は1枚の UI テクスチャの全体像を持ち、部分の差分を画像内へ書き込む。画像の差分から描画用の更新を作るテクスチャミラーとは、画像そのものを保持する責務を分ける。

use super::画像の寸法def::画像の寸法;
use super::画像の部分更新def::{画像の書き込み位置, 画像の部分更新};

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

    pub(super) fn 部分を書き込む(&mut self, 位置: 画像の書き込み位置, 部分更新: &画像の部分更新) {
        let [パッチ幅, パッチ高さ] = 部分更新.寸法().画素数();
        let [幅, _] = self.寸法.画素数();
        let [x, y] = 位置.位置();
        for 行 in 0..パッチ高さ {
            let 全体開始位置 = ((y + 行) * 幅 + x) * 4;
            let パッチ開始位置 = 行 * パッチ幅 * 4;
            self.rgba8[全体開始位置..全体開始位置 + パッチ幅 * 4].copy_from_slice(&部分更新.rgba8()[パッチ開始位置..パッチ開始位置 + パッチ幅 * 4]);
        }
    }

    pub(super) fn try_uiテクスチャ素材を作る(&self) -> Result<blitz_render::UIテクスチャ素材, blitz_render::UIテクスチャ素材の生成Error> {
        self.寸法.try_画素からuiテクスチャ素材を作る(self.rgba8.clone())
    }
}
