//! ライティング入力の色・強度・環境光係数を検証済み値にする。

use thiserror::Error;

use crate::point_light_shadow::点光源の影の入力の生成Error;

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

/// 注意: `Eq`を導出しない。入れ子の`点光源の影の入力エラー`が浮動小数の値を持つためである。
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
    #[error("実用分割の混合率は有限かつ0以上1以下でなければならない")]
    混合率不正,
    #[error("距離区分の重なり率は有限かつ0.05以上0.10以下でなければならない")]
    重なり率不正,
    #[error("最大影距離は有限かつ正でなければならない")]
    最大影距離不正,
    #[error("明示の距離区分境界は有限かつ正で、カメラに近い順に狭義単調増加でなければならない")]
    明示の距離区分境界不正,
    #[error("明示の距離区分境界の最も遠い境界は最大影距離より手前でなければならない")]
    明示の距離区分境界が最大影距離を超えた,
    #[error("キャスター余白は有限かつ0以上でなければならない")]
    キャスター余白不正,
    #[error("シャドウマップの一辺は2の冪で256以上4096以下でなければならない")]
    影の一辺解像度不正,
    #[error("多段の構築に使うカメラ視錐台が退化している")]
    多段視錐台不正,
}
