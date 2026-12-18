//! @explain 動く部分木の根の親、元のゲームオブジェクトへの経路、変換を読む。

use blitz_math::{クォータニオン, 位置, 変換, 軸ごとの倍率};

use crate::asset::実行時形式::scene::bytes::読取位置;
use crate::asset::実行時形式::scene::メッシュ要素のバイト長::個体配置長;
use crate::asset::実行時形式::scene::要素の読み取り::try_行列を読む;
use crate::asset::{
    インスタンスの識別子の番号, バイト列の読み書きError, プレハブの生成Error, 元のゲームオブジェクトの番号, 元のゲームオブジェクトへの経路, 動く部分木の根, 根の添字, 静的TRS
};

use super::super::{プレハブの実行時形式の読み書きError, 行列長};

pub(super) const 根の最小長: usize = size_of::<u8>() + 行列長 + 個体配置長;

pub(super) fn try_根を読む(入力: &mut 読取位置<'_>) -> Result<動く部分木の根, プレハブの実行時形式の読み書きError> {
    let 親の根と元のゲームオブジェクト = match 入力.try_u8()? {
        0 => None,
        1 => Some((根の添字::new(入力.try_usize()?), try_経路を読む(入力)?)),
        不明 => return Err(バイト列の読み書きError::不正な有無判別値(不明).into()),
    };
    let 親の根から親までの変換 = 変換::from列優先配列(try_行列を読む(入力)?);
    let 位置 = 位置::try_from_xyz配列([入力.try_f32()?, 入力.try_f32()?, 入力.try_f32()?]).map_err(|_| プレハブの生成Error::位置が非有限)?;
    let 回転 = クォータニオン::try_from単位長のxyzw配列([入力.try_f32()?, 入力.try_f32()?, 入力.try_f32()?, 入力.try_f32()?]).map_err(プレハブの生成Error::回転が不正)?;
    let 大きさ = 軸ごとの倍率::try_from_xyz配列([入力.try_f32()?, 入力.try_f32()?, 入力.try_f32()?]).map_err(|_| プレハブの生成Error::大きさが不正)?;
    Ok(動く部分木の根 {
        親の根と元のゲームオブジェクト,
        親の根から親までの変換,
        ローカル変換: 静的TRS::new(位置, 回転, 大きさ),
    })
}

fn try_経路を読む(入力: &mut 読取位置<'_>) -> Result<元のゲームオブジェクトへの経路, プレハブの実行時形式の読み書きError> {
    let 件数 = 入力.try_件数(size_of::<u32>())?;
    let mut インスタンスの列 = Vec::with_capacity(件数);
    for _ in 0..件数 {
        インスタンスの列.push(インスタンスの識別子の番号::new(入力.try_u32()?));
    }
    Ok(元のゲームオブジェクトへの経路::new(インスタンスの列, 元のゲームオブジェクトの番号::new(入力.try_u32()?)))
}
