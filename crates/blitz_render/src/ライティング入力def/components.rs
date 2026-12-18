//! @explain ライティング入力の色・強度・環境光係数を確認済みの値にする。

use blitz_design::M不変Data;
use thiserror::Error;

use crate::error::多段設定の生成Error;
use crate::点光源の影::点光源の影の入力の生成Error;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 光色([f32; 3]);

impl 光色 {
    pub fn try_new(r: f32, g: f32, b: f32) -> Result<Self, ライティング入力Error> {
        let 値 = [r, g, b];
        if 値.iter().any(|成分| !成分.is_finite() || *成分 < 0.0) {
            return Err(ライティング入力Error::色不正);
        }
        Ok(Self(値))
    }

    pub(crate) fn 配列(self) -> [f32; 3] {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 光強度(f32);

impl 光強度 {
    pub fn try_new(値: f32) -> Result<Self, ライティング入力Error> {
        if !値.is_finite() || 値 < 0.0 {
            return Err(ライティング入力Error::強度不正);
        }
        Ok(Self(値))
    }

    pub(crate) fn 値(self) -> f32 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 環境光係数(f32);

impl 環境光係数 {
    pub fn try_new(値: f32) -> Result<Self, ライティング入力Error> {
        if !値.is_finite() || !(0.0..=1.0).contains(&値) {
            return Err(ライティング入力Error::環境光係数不正);
        }
        Ok(Self(値))
    }

    pub(crate) fn 値(self) -> f32 {
        self.0
    }
}

/// @explain @contract @purpose 光の値・局所光源列の容量・影の宣言の失敗。多段設定の失敗は入れ子の`多段設定が不正`に包んでそのまま返す。
/// 注意: `Eq`を導出しない。入れ子の`点光源の影の入力の生成Error`が浮動小数の値を持つためである。
#[derive(Debug, Clone, Copy, Error, PartialEq)]
pub enum ライティング入力Error {
    #[error("光色は有限かつ0以上でなければならない")]
    色不正,
    #[error("光強度は有限かつ0以上でなければならない")]
    強度不正,
    #[error("環境光係数は有限かつ0以上1以下でなければならない")]
    環境光係数不正,
    #[error("方向光の向きは有限かつゼロ長であってはならない")]
    方向不正,
    #[error("点光源の位置は有限でなければならない")]
    点光源位置不正,
    #[error("局所光源列の件数{件数}がGPUのレコード列の容量{上限}を超えている")]
    局所光源列の件数が上限を超えた { 件数: usize, 上限: usize },
    #[error("影を落とす点光源の件数{件数}が立方体配列の持てる件数{上限}を超えている")]
    影を落とす点光源の件数が上限を超えた { 件数: usize, 上限: usize },
    #[error("影を落とす点光源の宣言を受理できない: {0}")]
    影を落とす点光源の宣言が不正(#[from] 点光源の影の入力の生成Error),
    #[error("影の注視点の全成分は有限でなければならない")]
    影注視点不正,
    #[error("影の光源距離は有限かつ正でなければならない")]
    影光源距離不正,
    #[error("影の正射影範囲は有限かつ正で、近クリップが遠クリップより手前でなければならない")]
    影正射影範囲不正,
    #[error(transparent)]
    多段設定が不正(#[from] 多段設定の生成Error),
}

impl M不変Data for ライティング入力Error {}
