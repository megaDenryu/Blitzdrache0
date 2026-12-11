//! 動く部分木の根を、親と元の番号、アフィン変換、ローカル変換の順に読み書きする。

use blitz_math::{クォータニオン, 位置, 変換, 軸ごとの倍率};

use super::super::scene::bytes::{書込先, 読取位置};
use super::super::scene::メッシュ要素のバイト長::個体配置長;
use super::super::scene::要素の書き込み::try_行列を書く;
use super::super::scene::要素の読み取り::try_行列を読む;
use super::プレハブの実行時形式の読み書きError;
use crate::asset::{バイト列の読み書きError, プレハブの生成Error, 元のゲームオブジェクトの番号, 動く部分木の根, 根の添字, 静的TRS};

pub(super) const 行列長: usize = 16 * size_of::<f32>();
pub(super) const 根の最小長: usize = 1 + 行列長 + 個体配置長;

pub(super) fn try_根を読む(入力: &mut 読取位置<'_>) -> Result<動く部分木の根, プレハブの実行時形式の読み書きError> {
    let (親の根, 元のゲームオブジェクト) = match 入力.try_u8()? {
        0 => (None, None),
        1 => (Some(根の添字::new(入力.try_usize()?)), Some(元のゲームオブジェクトの番号::new(入力.try_u32()?))),
        不明 => return Err(バイト列の読み書きError::不正な有無判別値(不明).into()),
    };
    let 親の根から親までの変換 = 変換::from列優先配列(try_行列を読む(入力)?);
    let 位置 = 位置::try_from_xyz配列([入力.try_f32()?, 入力.try_f32()?, 入力.try_f32()?])
        .map_err(|_| プレハブの生成Error::位置が非有限)?;
    let 回転 = クォータニオン::try_from単位長のxyzw配列([入力.try_f32()?, 入力.try_f32()?, 入力.try_f32()?, 入力.try_f32()?])
        .map_err(プレハブの生成Error::回転が不正)?;
    let 大きさ = 軸ごとの倍率::try_from_xyz配列([入力.try_f32()?, 入力.try_f32()?, 入力.try_f32()?])
        .map_err(|_| プレハブの生成Error::大きさが不正)?;
    Ok(動く部分木の根 {
        親の根,
        元のゲームオブジェクト,
        親の根から親までの変換,
        ローカル変換: 静的TRS::new(位置, 回転, 大きさ),
    })
}

pub(super) fn try_根を書く(出力: &mut 書込先, 根: &動く部分木の根) -> Result<(), プレハブの実行時形式の読み書きError> {
    if let (Some(親の根), Some(元の番号)) = (根.親の根, 根.元のゲームオブジェクト) {
        出力.u8(1);
        出力.try_件数(親の根.添字())?;
        出力.u32(元の番号.番号());
    } else {
        出力.u8(0);
    }
    try_行列を書く(出力, 根.親の根から親までの変換)?;
    let ローカル変換 = 根.ローカル変換;
    let 成分 = ローカル変換.平行移動().境界用xyz配列().into_iter()
        .chain(ローカル変換.回転().境界用xyzw配列())
        .chain(ローカル変換.スケール().境界用xyz配列());
    for 値 in 成分 {
        出力.try_f32(値)?;
    }
    Ok(())
}
