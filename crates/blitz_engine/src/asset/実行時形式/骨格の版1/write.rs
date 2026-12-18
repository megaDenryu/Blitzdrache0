//! @explain 形式版1の内容を、関節の列・クリップの列の順に書く。

use super::super::scene::bytes::書込先;
use super::super::scene::要素の書き込み::{try_クリップを書く, try_ジョイントを書く};
use super::骨格の実行時形式の読み書きError;
use crate::asset::骨格の実行用の形;

pub(super) fn try_骨格の内容を書く(骨格: &骨格の実行用の形) -> Result<Vec<u8>, 骨格の実行時形式の読み書きError> {
    let mut 出力 = 書込先::new();
    let ジョイント一覧 = &骨格.スキン().ジョイント一覧;
    出力.try_件数(ジョイント一覧.len())?;
    for (関節添字, (ジョイント, 骨の番号)) in ジョイント一覧.iter().zip(骨格.骨の番号list()).enumerate() {
        出力.u32(骨の番号.番号());
        try_ジョイントを書く(&mut 出力, ジョイント, 関節添字)?;
    }
    出力.try_件数(骨格.クリップlist().len())?;
    for 番号付き in 骨格.クリップlist() {
        出力.u32(番号付き.クリップの番号().番号());
        try_クリップを書く(&mut 出力, 番号付き.クリップ(), Some(ジョイント一覧.len()))?;
    }
    Ok(出力.完了する())
}
