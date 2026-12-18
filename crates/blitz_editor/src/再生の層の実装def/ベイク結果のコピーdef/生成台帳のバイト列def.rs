//! @explain @contract @see 生成台帳のバイト列: 再ベイク先か再生が読む出力先の生成台帳のファイルを、そのまま読んだバイト列。
//! 生成台帳は公開完了印であり、バイト列が同じなら、走っている世界に効く出力(人物の名簿の生成物を含む)が同じと見なす。生成台帳は出力の全部を覆わず、宣言したアセットと遠景は行を持たない(`ベイク結果のコピー` の冒頭の注意)。再生中の再ベイクが、「最後に世界へ反映できた生成台帳」と再ベイク先の生成台帳を比べて、反映するかを決める。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::絶対ファイルパス;

use super::コピーerror::コピーError;

/// @explain 生成台帳のバイト列とは、生成台帳のファイルの中身を、解釈せずにそのまま読んだバイト列のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::再生の層の実装def) struct 生成台帳のバイト列(Vec<u8>);
impl M不変Data for 生成台帳のバイト列 {}
impl MValueObject for 生成台帳のバイト列 {}

impl 生成台帳のバイト列 {
    pub(super) fn try_read(ファイル: &絶対ファイルパス) -> Result<Self, コピーError> {
        ファイル.try_readバイト列().map(Self).map_err(|原因| コピーError::ファイルを読めなかった { ファイル: ファイル.clone(), 原因 })
    }
}
