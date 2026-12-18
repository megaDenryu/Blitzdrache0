//! @explain ジョイント階層を読み、頂点スキン属性との整合を検査する。

use crate::asset::実行時形式::{シーン内容の読み書きError, スキンの読み書きError, バイト列の読み書きError};
use blitz_math::{クォータニオン, ローカル, 位置, 変換, 軸ごとの倍率};

use super::super::bytes::読取位置;
use crate::asset::{joint::ジョイント, static_trs::静的TRS, trsの成分の生成error::TRSの成分の生成Error, スキンデータdef::スキンデータ, スキン頂点属性def::スキン頂点属性};

pub(in crate::asset::実行時形式) const ジョイント最小長: usize = 105;

pub(in crate::asset::実行時形式::scene) fn try_読む(入力: &mut 読取位置<'_>) -> Result<Option<スキンデータ>, シーン内容の読み書きError> {
    match 入力.try_u8()? {
        0 => Ok(None),
        1 => {
            let ジョイント数 = 入力.try_件数(ジョイント最小長)?;
            if ジョイント数 == 0 {
                return Err(スキンの読み書きError::ジョイントなし.into());
            }
            let mut ジョイント一覧 = Vec::with_capacity(ジョイント数);
            for ジョイント添字 in 0..ジョイント数 {
                ジョイント一覧.push(try_ジョイントを読む(入力, ジョイント添字)?);
            }
            Ok(Some(スキンデータ { ジョイント一覧 }))
        }
        不正 => Err(バイト列の読み書きError::不正な有無判別値(不正).into()),
    }
}

pub(in crate::asset::実行時形式) fn try_ジョイントを読む(入力: &mut 読取位置<'_>, ジョイント添字: usize) -> Result<ジョイント, シーン内容の読み書きError> {
    let 親添字 = match 入力.try_u8()? {
        0 => None,
        1 => Some(入力.try_usize()?),
        不正 => return Err(バイト列の読み書きError::不正な有無判別値(不正).into()),
    };
    if let Some(親添字) = 親添字
        && 親添字 >= ジョイント添字
    {
        return Err(スキンの読み書きError::親添字順序違反 { ジョイント添字, 親添字 }.into());
    }
    let 逆バインド行列 = 変換::<ローカル, ローカル>::from列優先配列(super::matrix::try_行列を読む(入力)?);
    Ok(ジョイント::try_new(親添字, 逆バインド行列, try_静的trsを読む(入力)?)?)
}

fn try_静的trsを読む(入力: &mut 読取位置<'_>) -> Result<静的TRS, シーン内容の読み書きError> {
    let 平行移動 = 位置::try_from_xyz配列([入力.try_f32()?, 入力.try_f32()?, 入力.try_f32()?]).map_err(|_| TRSの成分の生成Error::平行移動が非有限)?;
    let 回転 = クォータニオン::try_from単位長のxyzw配列([入力.try_f32()?, 入力.try_f32()?, 入力.try_f32()?, 入力.try_f32()?]).map_err(|_| TRSの成分の生成Error::回転が不正)?;
    let スケール = 軸ごとの倍率::try_from_xyz配列([入力.try_f32()?, 入力.try_f32()?, 入力.try_f32()?]).map_err(|_| TRSの成分の生成Error::スケールが非有限)?;
    Ok(静的TRS::new(平行移動, 回転, スケール))
}

/// @purpose 描画対象でなく属性一覧そのものを受け取るのは、描画対象の形状が形式バージョンによって変わる一方、この検査の内容は変わらないためである。
pub(in crate::asset::実行時形式::scene) fn check頂点属性<'a>(
    描画対象ごとの属性一覧: impl Iterator<Item = Option<&'a Vec<スキン頂点属性>>>, スキン: Option<&スキンデータ>
) -> Result<(), スキンの読み書きError> {
    let ジョイント数 = スキン.map(|値| 値.ジョイント一覧.len());
    for 属性一覧 in 描画対象ごとの属性一覧 {
        let Some(属性一覧) = 属性一覧 else {
            continue;
        };
        let Some(ジョイント数) = ジョイント数 else {
            return Err(スキンの読み書きError::スキンなし頂点属性);
        };
        for 属性 in 属性一覧 {
            for &添字 in &属性.ジョイント添字 {
                if usize::from(添字) >= ジョイント数 {
                    return Err(スキンの読み書きError::スキンジョイント範囲外 {
                        ジョイント添字: 添字, ジョイント数
                    });
                }
            }
        }
    }
    Ok(())
}
