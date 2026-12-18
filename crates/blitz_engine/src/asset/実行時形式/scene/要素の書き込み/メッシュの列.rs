//! @explain @coupled @purpose @rejected 詳細段番号順に並んだメッシュlistを書く。地形の詳細段とインスタンス群の原型が同じ並びを使う。
//! 詳細段1件の書き出しを呼び出し元から受けるのは、版によってメッシュの並びが違うためであり、
//! 版の判別をこの工程が持つとメッシュの並びを決める箇所が2つに増える。

use super::super::bytes::書込先;
use crate::asset::メッシュデータdef::メッシュデータ;
use crate::asset::実行時形式::シーン内容の読み書きError;

type 詳細段の書き出し = fn(&mut 書込先, &メッシュデータ, Option<usize>) -> Result<(), シーン内容の読み書きError>;

pub(crate) fn try_書く(出力: &mut 書込先, 詳細段一覧: &[メッシュデータ], ジョイント数: Option<usize>, 詳細段を書く: 詳細段の書き出し) -> Result<(), シーン内容の読み書きError> {
    出力.try_件数(詳細段一覧.len())?;
    for メッシュ in 詳細段一覧 {
        詳細段を書く(出力, メッシュ, ジョイント数)?;
    }
    Ok(())
}
