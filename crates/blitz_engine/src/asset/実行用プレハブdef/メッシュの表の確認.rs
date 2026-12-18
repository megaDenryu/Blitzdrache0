//! @explain メッシュの表の全項目の形と、描く物から表への参照を検査する。

use super::{プレハブで描く物, プレハブの生成Error, メッシュの添字, 骨格への参照の表};
use crate::asset::{メッシュの形の確認, メッシュデータ};

pub(super) fn check描く物の列(
    描く物の列: &[プレハブで描く物], 根の件数: usize, メッシュの表: &[メッシュデータ], 材質の件数: usize, 骨格の表: &骨格への参照の表
) -> Result<(), プレハブの生成Error> {
    let mut 使用済み = vec![false; メッシュの表.len()];
    for 描く物 in 描く物の列 {
        let 添字 = 描く物.メッシュの添字();
        let メッシュ = メッシュの表.get(添字.添字()).ok_or(プレハブの生成Error::メッシュが範囲外(添字))?;
        描く物.check参照と配置(メッシュ, 根の件数, 材質の件数, 骨格の表)?;
        使用済み[添字.添字()] = true;
    }
    for (添字, (メッシュ, 使用済み)) in メッシュの表.iter().zip(使用済み).enumerate() {
        if !使用済み {
            return Err(プレハブの生成Error::メッシュが使われていない(メッシュの添字::new(添字)));
        }
        checkメッシュ(メッシュ)?;
    }
    Ok(())
}

fn checkメッシュ(メッシュ: &メッシュデータ) -> Result<(), プレハブの生成Error> {
    メッシュの形の確認::checkメッシュの形(メッシュ)?;
    if !メッシュ.インデックス一覧.len().is_multiple_of(3) {
        return Err(プレハブの生成Error::インデックス数が3の倍数でない);
    }
    if メッシュ.スキン頂点属性一覧.is_some() {
        return Err(プレハブの生成Error::スキン頂点属性を持つ);
    }
    for 頂点 in &メッシュ.頂点一覧 {
        if !頂点.テクスチャ座標().into_iter().all(f32::is_finite) {
            return Err(プレハブの生成Error::テクスチャ座標が非有限);
        }
    }
    Ok(())
}
