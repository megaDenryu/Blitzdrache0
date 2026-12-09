//! 生成台帳のバイト列: 焼き場か再生が読む出力先の生成台帳のファイルを、そのまま読んだバイト列。
//! 生成台帳は公開完了印であり、コンパイラの出力の全部(人物の名簿の生成物を含む)を覆うため、バイト列が同じなら出力が同じと見なせる。人物の焼き直しが、「最後に世界へ反映できた生成台帳」と焼き場の生成台帳を比べて、反映するかを決める。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::絶対ファイルパス;

use super::写しerror::写しError;

/// 生成台帳のバイト列とは、生成台帳のファイルの中身を、解釈せずにそのまま読んだバイト列のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::再生の層の実装def) struct 生成台帳のバイト列(Vec<u8>);
impl M不変Data for 生成台帳のバイト列 {}
impl MValueObject for 生成台帳のバイト列 {}

impl 生成台帳のバイト列 {
    /// 生成台帳のファイルを読む。
    pub(super) fn try_read(ファイル: &絶対ファイルパス) -> Result<Self, 写しError> {
        ファイル
            .try_readバイト列()
            .map(Self)
            .map_err(|原因| 写しError::ファイルを読めなかった { ファイル: ファイル.clone(), 原因 })
    }
}
