//! @explain 実行用プレハブの材質と、テクスチャの表への参照を検査する処理を持つ。

use super::{テクスチャの添字, プレハブの生成Error};
use crate::asset::地表の層の重ね合わせデータの生成Error;
use crate::asset::実行時形式::scene::checkマテリアル係数;
use crate::地表層テクスチャ集::地表層の数;

/// @explain プレハブの材質とは、実行用プレハブの描く物に適用する係数とテクスチャの添字の組のことである。
#[derive(Debug, Clone, PartialEq)]
pub enum プレハブの材質 {
    金属粗さの物理ベース材質 {
        ベースカラー: Option<テクスチャの添字>,
        金属粗さ: Option<テクスチャの添字>,
        法線マップ: Option<テクスチャの添字>,
        /// @explain ベースカラーのRGBA係数。
        ベースカラー係数: [f32; 4],
        金属度係数: f32,
        粗さ係数: f32,
    },
    /// @explain 地表の層を重みで混ぜる材質。
    地表の層の重ね合わせ {
        重みテクスチャ: テクスチャの添字,
        /// @explain 地表層の順に並べた、タイルを貼る倍率。
        層ごとのタイル倍率: [f32; 地表層の数],
        金属度係数: f32,
        粗さ係数: f32,
    },
}

impl blitz_design::M不変Data for プレハブの材質 {}
impl blitz_design::MValueObject for プレハブの材質 {}

impl プレハブの材質 {
    fn check係数と使用するテクスチャ(&self, 使用済み: &mut [bool]) -> Result<(), プレハブの生成Error> {
        let 添字の列 = match *self {
            Self::金属粗さの物理ベース材質 {
                ベースカラー,
                金属粗さ,
                法線マップ,
                ベースカラー係数,
                金属度係数,
                粗さ係数,
            } => {
                for 係数 in ベースカラー係数.into_iter().chain([金属度係数, 粗さ係数]) {
                    checkマテリアル係数(係数)?;
                }
                [ベースカラー, 金属粗さ, 法線マップ]
            }
            Self::地表の層の重ね合わせ {
                重みテクスチャ,
                層ごとのタイル倍率,
                金属度係数,
                粗さ係数,
            } => {
                for (層番号, 倍率) in 層ごとのタイル倍率.into_iter().enumerate() {
                    if !倍率.is_finite() || 倍率 <= 0.0 {
                        return Err(地表の層の重ね合わせデータの生成Error::タイル倍率が正の有限値でない { 層番号 }.into());
                    }
                }
                for (係数の名前, 係数) in [("金属度係数", 金属度係数), ("粗さ係数", 粗さ係数)] {
                    if !(0.0..=1.0).contains(&係数) {
                        return Err(地表の層の重ね合わせデータの生成Error::係数範囲外 { 係数の名前 }.into());
                    }
                }
                [Some(重みテクスチャ), None, None]
            }
        };
        for 添字 in 添字の列.into_iter().flatten() {
            let 使用済み = 使用済み.get_mut(添字.添字()).ok_or(プレハブの生成Error::テクスチャが範囲外(添字))?;
            *使用済み = true;
        }
        Ok(())
    }
}

pub(super) fn check材質の表(材質の表: &[プレハブの材質], テクスチャの件数: usize) -> Result<(), プレハブの生成Error> {
    let mut 使用済み = vec![false; テクスチャの件数];
    for 材質 in 材質の表 {
        材質.check係数と使用するテクスチャ(&mut 使用済み)?;
    }
    if let Some(添字) = 使用済み.iter().position(|&使用済み| !使用済み) {
        return Err(プレハブの生成Error::テクスチャが使われていない(テクスチャの添字::new(添字)));
    }
    Ok(())
}
