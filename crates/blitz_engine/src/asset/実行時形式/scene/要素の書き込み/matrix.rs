//! @explain @coupled 4行4列の列優先行列を書く。描画対象の配置とジョイントの逆バインド行列が同じ並びを使う。

use crate::asset::実行時形式::シーン内容の読み書きError;
use blitz_math::変換;

use super::super::bytes::書込先;

pub(crate) fn try_行列を書く<元, 先>(出力: &mut 書込先, 変換: 変換<元, 先>) -> Result<(), シーン内容の読み書きError> {
    for 列 in 変換.gpu境界用の列優先配列() {
        for 値 in 列 {
            出力.try_f32(値)?;
        }
    }
    Ok(())
}
