//! トポロジカル順のジョイント階層とバインド情報を書く。

use super::super::super::アセットの実行時形式の読み書きError;
use super::super::bytes::書込先;
use crate::asset::{joint::ジョイント, static_trs::静的TRS, スキンデータdef::スキンデータ};

pub(crate) fn try_書く(出力: &mut 書込先, スキン: Option<&スキンデータ>) -> Result<(), アセットの実行時形式の読み書きError> {
    let Some(スキン) = スキン else {
        出力.u8(0);
        return Ok(());
    };
    if スキン.ジョイント一覧.is_empty() {
        return Err(アセットの実行時形式の読み書きError::ジョイントなし);
    }
    出力.u8(1);
    出力.try_件数(スキン.ジョイント一覧.len())?;
    for (添字, ジョイント) in スキン.ジョイント一覧.iter().enumerate() {
        try_ジョイントを書く(出力, ジョイント, 添字)?;
    }
    Ok(())
}

fn try_ジョイントを書く(出力: &mut 書込先, ジョイント: &ジョイント, ジョイント添字: usize) -> Result<(), アセットの実行時形式の読み書きError> {
    match ジョイント.親添字() {
        None => 出力.u8(0),
        Some(親添字) if 親添字 < ジョイント添字 => {
            出力.u8(1);
            出力.try_件数(親添字)?;
        }
        Some(親添字) => {
            return Err(アセットの実行時形式の読み書きError::親添字順序違反 { ジョイント添字, 親添字 });
        }
    }
    super::matrix::try_行列を書く(出力, ジョイント.逆バインド行列())?;
    try_trsを書く(出力, &ジョイント.バインド時())
}

fn try_trsを書く(出力: &mut 書込先, 値: &静的TRS) -> Result<(), アセットの実行時形式の読み書きError> {
    let 平行移動 = 値.平行移動();
    let 平行移動 = [平行移動.x().値(), 平行移動.y().値(), 平行移動.z().値()];
    for 成分 in 平行移動.into_iter().chain(値.回転().境界用xyzw配列()).chain(値.スケール().境界用xyz配列()) {
        出力.try_f32(成分)?;
    }
    Ok(())
}
