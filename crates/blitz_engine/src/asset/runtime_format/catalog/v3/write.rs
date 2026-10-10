//! 版3のカタログ内容を検査用に組み立てる。

use super::super::super::scene::bytes::書込先;
use super::super::super::アセットの実行時形式の読み書きError;
use super::super::bytes;
use crate::asset::ファイルに書くカタログ;

pub(in crate::asset::runtime_format::catalog) fn カタログ内容を書く(カタログ: &ファイルに書くカタログ) -> Result<Vec<u8>, アセットの実行時形式の読み書きError> {
    let 一覧 = bytes::安定id順に並べる(カタログ);
    let mut 出力 = 書込先::new();
    出力.try_件数(一覧.len())?;
    for (id, 項目) in 一覧 {
        bytes::try_項目本体を書く(&mut 出力, id, 項目)?;
        let メタデータ = 項目.メタデータ();
        出力.u64(メタデータ.頂点数);
        出力.u64(メタデータ.インデックス数);
        出力.u64(メタデータ.テクスチャ格納バイト数);
        出力.u64(メタデータ.個体数);
    }
    Ok(出力.完了する())
}
