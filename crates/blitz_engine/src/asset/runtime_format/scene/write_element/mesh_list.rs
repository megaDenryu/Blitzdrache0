//! 段番号順に並んだメッシュ列を書く。地形の詳細段とインスタンス群の原型が同じ並びを使う。
//! 段1件の書き出しを呼び出し元から受けるのは、版によってメッシュの並びが違うためであり、
//! 版の判別をこの工程が持つとメッシュの並びを決める箇所が2つに増える。

use super::super::super::アセットの実行時形式の読み書きError;
use super::super::bytes::書込先;
use crate::asset::mesh_data::メッシュデータ;

type 段の書き出し = fn(&mut 書込先, &メッシュデータ, Option<usize>) -> Result<(), アセットの実行時形式の読み書きError>;

pub(in crate::asset::runtime_format::scene) fn try_書く(
    出力: &mut 書込先, 段一覧: &[メッシュデータ], ジョイント数: Option<usize>, 段を書く: 段の書き出し
) -> Result<(), アセットの実行時形式の読み書きError> {
    出力.try_件数(段一覧.len())?;
    for メッシュ in 段一覧 {
        段を書く(出力, メッシュ, ジョイント数)?;
    }
    Ok(())
}
