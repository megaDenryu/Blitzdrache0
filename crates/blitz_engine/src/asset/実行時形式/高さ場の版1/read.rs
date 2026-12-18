//! @explain 版1の高さ場内容を境界検査して復元する。標本の列を確保する前に、格子点数の積と1標本のバイト数の積が
//! 残りバイト数に収まることを確認する。件数が1つのu32でなく2方向の積で決まるため、確保前の検査を明示的に呼ぶ。

use crate::asset::実行時形式::バイト列の読み書きError;
use blitz_math::{メートル, 大域メートル};

use super::super::scene::bytes::読取位置;
use super::super::高さ場の実行時形式の読み書きerror::高さ場の実行時形式の読み書きError;
use crate::高さ場::{高さ場, 高さ場諸元};

/// @explain 高さ1つのバイト数。
const 標本のバイト数: usize = 4;

pub(super) fn try_高さ場内容を読む(内容: &[u8]) -> Result<高さ場, 高さ場の実行時形式の読み書きError> {
    let mut 入力 = 読取位置::new(内容);
    let 格子原点の東成分 = 大域メートル::new(入力.try_f64()?);
    let 格子原点の南成分 = 大域メートル::new(入力.try_f64()?);
    let 格子間隔 = メートル::new(入力.try_f32()?);
    let 東方向の格子点数 = 入力.try_u32()?;
    let 南方向の格子点数 = 入力.try_u32()?;
    let 諸元 = 高さ場諸元::try_new(格子原点の東成分, 格子原点の南成分, 格子間隔, 東方向の格子点数, 南方向の格子点数)?;
    let 標本数 = usize::try_from(諸元.標本数()).map_err(|_| バイト列の読み書きError::長さ表現不能)?;
    入力.check宣言件数を確保前に(標本数, 標本のバイト数)?;
    let mut 高さlist = Vec::with_capacity(標本数);
    for _ in 0..標本数 {
        高さlist.push(メートル::new(入力.try_f32()?));
    }
    入力.check完了()?;
    Ok(高さ場::try_new(諸元, 高さlist)?)
}
