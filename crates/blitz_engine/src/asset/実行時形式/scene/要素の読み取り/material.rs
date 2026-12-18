//! @explain 版1から版3までの材質1件を読む。材質特徴集合を持たない並びであり、テクスチャの有無だけが材質の機能を決める。

use super::super::bytes::読取位置;
use super::texture::try_版4までのテクスチャを読む as テクスチャを読む;
use super::材質の要素::{try_係数を読む, 金属粗さPBRの種別番号};
use crate::asset::pbr_material_data::金属粗さの物理ベース材質データ;
use crate::asset::マテリアルデータdef::マテリアルデータ;
use crate::asset::実行時形式::{シーン内容の読み書きError, 材質の読み書きError};

pub(in crate::asset::実行時形式::scene) fn try_読む(入力: &mut 読取位置<'_>) -> Result<マテリアルデータ, シーン内容の読み書きError> {
    let 種別 = 入力.try_u32()?;
    if 種別 != 金属粗さPBRの種別番号 {
        return Err(材質の読み書きError::未知のマテリアル種別(種別).into());
    }
    Ok(マテリアルデータ::金属粗さPBR(金属粗さの物理ベース材質データ {
        ベースカラー: テクスチャを読む(入力)?,
        金属粗さ: テクスチャを読む(入力)?,
        法線マップ: テクスチャを読む(入力)?,
        ベースカラー係数: [try_係数を読む(入力)?, try_係数を読む(入力)?, try_係数を読む(入力)?, try_係数を読む(入力)?],
        金属度係数: try_係数を読む(入力)?,
        粗さ係数: try_係数を読む(入力)?,
    }))
}
