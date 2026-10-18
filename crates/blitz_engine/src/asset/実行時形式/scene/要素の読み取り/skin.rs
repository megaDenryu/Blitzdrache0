//! ジョイント階層を読み、頂点スキン属性との整合を検査する。

use blitz_math::{ローカル, 変換};

use super::super::super::アセットの実行時形式の読み書きError;
use super::super::bytes::読取位置;
use crate::asset::{joint::ジョイント, static_trs::静的TRS, スキンデータdef::スキンデータ, スキン頂点属性def::スキン頂点属性};

const ジョイント最小長: usize = 105;

pub(in crate::asset::実行時形式::scene) fn try_読む(入力: &mut 読取位置<'_>) -> Result<Option<スキンデータ>, アセットの実行時形式の読み書きError> {
    match 入力.try_u8()? {
        0 => Ok(None),
        1 => {
            let ジョイント数 = 入力.try_件数(ジョイント最小長)?;
            if ジョイント数 == 0 {
                return Err(アセットの実行時形式の読み書きError::ジョイントなし);
            }
            let mut ジョイント一覧 = Vec::with_capacity(ジョイント数);
            for ジョイント添字 in 0..ジョイント数 {
                ジョイント一覧.push(try_ジョイントを読む(入力, ジョイント添字)?);
            }
            Ok(Some(スキンデータ { ジョイント一覧 }))
        }
        不正 => Err(アセットの実行時形式の読み書きError::不正な有無判別値(不正)),
    }
}

fn try_ジョイントを読む(入力: &mut 読取位置<'_>, ジョイント添字: usize) -> Result<ジョイント, アセットの実行時形式の読み書きError> {
    let 親添字 = match 入力.try_u8()? {
        0 => None,
        1 => Some(入力.try_usize()?),
        不正 => return Err(アセットの実行時形式の読み書きError::不正な有無判別値(不正)),
    };
    if let Some(親添字) = 親添字
        && 親添字 >= ジョイント添字
    {
        return Err(アセットの実行時形式の読み書きError::親添字順序違反 { ジョイント添字, 親添字 });
    }
    let 逆バインド行列 = 変換::<ローカル, ローカル>::from列優先配列(super::matrix::try_行列を読む(入力)?);
    Ok(ジョイント::try_new(親添字, 逆バインド行列, try_静的trsを読む(入力)?)?)
}

fn try_静的trsを読む(入力: &mut 読取位置<'_>) -> Result<静的TRS, アセットの実行時形式の読み書きError> {
    let 平行移動 = [入力.try_f32()?, 入力.try_f32()?, 入力.try_f32()?];
    let 回転 = [入力.try_f32()?, 入力.try_f32()?, 入力.try_f32()?, 入力.try_f32()?];
    let スケール = [入力.try_f32()?, 入力.try_f32()?, 入力.try_f32()?];
    Ok(静的TRS::default().try_with平行移動(平行移動)?.try_with回転(回転)?.try_withスケール(スケール)?)
}

/// 描画対象でなく属性一覧そのものを受け取るのは、描画対象の形状が版で変わる一方この検査の内容は変わらないためである。
pub(in crate::asset::実行時形式::scene) fn check頂点属性<'a>(
    描画対象ごとの属性一覧: impl Iterator<Item = Option<&'a Vec<スキン頂点属性>>>, スキン: Option<&スキンデータ>
) -> Result<(), アセットの実行時形式の読み書きError> {
    let ジョイント数 = スキン.map(|値| 値.ジョイント一覧.len());
    for 属性一覧 in 描画対象ごとの属性一覧 {
        let Some(属性一覧) = 属性一覧 else {
            continue;
        };
        let Some(ジョイント数) = ジョイント数 else {
            return Err(アセットの実行時形式の読み書きError::スキンなし頂点属性);
        };
        for 属性 in 属性一覧 {
            for &添字 in &属性.ジョイント {
                if usize::from(添字) >= ジョイント数 {
                    return Err(アセットの実行時形式の読み書きError::スキンジョイント範囲外 {
                        ジョイント添字: 添字, ジョイント数
                    });
                }
            }
        }
    }
    Ok(())
}
