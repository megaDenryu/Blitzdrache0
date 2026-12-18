//! 描く状態。

use std::sync::Arc;

use super::{凸の切り抜き, 塗る操作, 変換の行列, 拡大の倍率, 経路, 線の形, 線の端, 線の継ぎ目, 線を引く操作};
use crate::幾何::{ずれ, 角};
use crate::色::塗りの色;

/// @proof @external @explain 描く状態とは、Canvas の `save()` と `restore()` が積んで戻す値の組(変換の行列・塗りの色・線の色・線の形・不透明度・切り抜き)のことである。
/// 塗る操作と線を引く操作は、その時点のこの値をコピーして持つ。設定のたびに書き換えるので、設計解釈マーカーを付けない。
#[derive(Debug, Clone)]
pub(super) struct 描く状態 {
    行列: 変換の行列,
    塗りの色: 塗りの色,
    線の色: 塗りの色,
    線の形: 線の形,
    不透明度: f64, // Canvas の `globalAlpha`
    切り抜きlist: Vec<凸の切り抜き>,
}

impl Default for 描く状態 {
    /// @explain @external Canvas の既定と同じ、単位行列・黒の塗りと線・太さ1の平らな線・不透明・切り抜き無し。
    fn default() -> Self {
        Self {
            行列: 変換の行列::default(),
            塗りの色: 塗りの色::default(),
            線の色: 塗りの色::default(),
            線の形: 線の形::default(),
            不透明度: 1.0,
            切り抜きlist: Vec::new(),
        }
    }
}

impl 描く状態 {
    pub(super) fn 行列(&self) -> 変換の行列 {
        self.行列
    }

    pub(super) fn 平行移動する(&mut self, ずれ: ずれ) {
        self.行列 = self.行列.with平行移動(ずれ);
    }

    pub(super) fn 回転する(&mut self, 角: 角) {
        self.行列 = self.行列.with回転(角);
    }

    pub(super) fn 拡大する(&mut self, 倍率: 拡大の倍率) {
        self.行列 = self.行列.with拡大(倍率);
    }

    pub(super) fn set塗りの色(&mut self, 塗りの色: 塗りの色) {
        self.塗りの色 = 塗りの色;
    }

    pub(super) fn set線の色(&mut self, 線の色: 塗りの色) {
        self.線の色 = 線の色;
    }

    pub(super) fn set線の太さ(&mut self, 太さ: f64) {
        self.線の形 = self.線の形.with太さ(太さ);
    }

    pub(super) fn set線の端(&mut self, 端: 線の端) {
        self.線の形 = self.線の形.with端(端);
    }

    pub(super) fn set線の継ぎ目(&mut self, 継ぎ目: 線の継ぎ目) {
        self.線の形 = self.線の形.with継ぎ目(継ぎ目);
    }

    pub(super) fn 不透明度(&self) -> f64 {
        self.不透明度
    }

    // @contract @external Canvas と同じく、0〜1の外か非数の不透明度は無視して今の不透明度のままにする。
    pub(super) fn set不透明度(&mut self, 不透明度: f64) {
        if (0.0..=1.0).contains(&不透明度) {
            self.不透明度 = 不透明度;
        }
    }

    pub(super) fn 切り抜きを足す(&mut self, 切り抜き: 凸の切り抜き) {
        self.切り抜きlist.push(切り抜き);
    }

    pub(super) fn to塗る操作(&self, 経路: Arc<経路>) -> 塗る操作 {
        塗る操作::from経路(経路, self.塗りの色.clone(), self.行列, self.不透明度, self.切り抜きlist.clone())
    }

    pub(super) fn to線を引く操作(&self, 経路: Arc<経路>) -> 線を引く操作 {
        線を引く操作::from経路(経路, self.線の色.clone(), self.線の形, self.行列, self.不透明度, self.切り抜きlist.clone())
    }
}
