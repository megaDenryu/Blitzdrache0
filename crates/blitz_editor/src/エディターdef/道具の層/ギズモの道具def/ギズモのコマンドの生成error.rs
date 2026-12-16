//! ギズモのコマンドの生成Error: ギズモで動かした値から、放したときに適用するコマンドを作れない理由。対象の種類ごとの理由を選択肢として持つ。
//! 参照: `_doc/設計/ゲームオブジェクトのギズモの実装の設計.md` の契約K3。

use blitz_chunk_editing_core::配置情報のコマンドの生成Error;
use blitz_editor_view::{画面に出す理由, 画面の案内};

/// ギズモのコマンドの生成Errorとは、ギズモで動かした値から、編集中のタブのファイルへ適用する置き換えのコマンドを作れない理由のことである。
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub(crate) enum ギズモのコマンドの生成Error {
    /// 配置情報のTransformを置き換えるコマンドを作れない。
    #[error(transparent)]
    配置情報(#[from] 配置情報のコマンドの生成Error),
}

impl 画面に出す理由 for ギズモのコマンドの生成Error {
    fn 画面への案内(&self) -> 画面の案内 {
        match self {
            Self::配置情報(理由) => 理由.画面への案内(),
        }
    }
}
