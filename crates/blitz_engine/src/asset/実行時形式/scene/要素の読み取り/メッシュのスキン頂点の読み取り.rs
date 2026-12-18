//! @explain @contract メッシュに任意で付くスキン頂点属性の一覧を読む工程。受け取るのは読取位置と頂点数、返すのは頂点数と同じ長さの属性列または不在である。
//! 触れるのは`スキン頂点属性一覧`だけであり、属性数が頂点数と一致するという不変条件をこの工程が守る。

use super::super::bytes::読取位置;
use super::super::メッシュ要素のバイト長::スキン頂点属性長;
use crate::asset::スキン頂点属性def::スキン頂点属性;
use crate::asset::実行時形式::{シーン内容の読み書きError, スキンの読み書きError, バイト列の読み書きError};

pub(super) fn try_読む(入力: &mut 読取位置<'_>, 頂点数: usize) -> Result<Option<Vec<スキン頂点属性>>, シーン内容の読み書きError> {
    match 入力.try_u8()? {
        0 => Ok(None),
        1 => {
            let 属性数 = 入力.try_件数(スキン頂点属性長)?;
            if 属性数 != 頂点数 {
                return Err(スキンの読み書きError::スキン頂点属性数不一致 { 属性数, 頂点数 }.into());
            }
            let mut 一覧 = Vec::with_capacity(属性数);
            for _ in 0..属性数 {
                一覧.push(スキン頂点属性 {
                    ジョイント添字: [入力.try_u16()?, 入力.try_u16()?, 入力.try_u16()?, 入力.try_u16()?],
                    ウェイト: [入力.try_f32()?, 入力.try_f32()?, 入力.try_f32()?, 入力.try_f32()?],
                });
            }
            Ok(Some(一覧))
        }
        不正 => Err(バイト列の読み書きError::不正な有無判別値(不正).into()),
    }
}
