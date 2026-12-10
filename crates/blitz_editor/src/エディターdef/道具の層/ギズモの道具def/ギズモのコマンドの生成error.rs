//! ギズモのコマンドの生成Error: ギズモで動かした値から、放したときに当てるコマンドを作れない理由。対象の選択肢ごとの理由を選択肢に持つ。
//! 参照: `_doc/設計/ゲームオブジェクトのギズモの実装の設計.md` の契約K3。

use blitz_chunk_editing_core::配置情報のコマンドの生成Error;

/// ギズモのコマンドの生成Errorとは、ギズモで動かした値から、宛先のファイルへ当てる置き換えのコマンドを作れない理由のことである。
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub(crate) enum ギズモのコマンドの生成Error {
    /// 配置情報のTransformを置き換えるコマンドを作れない。
    #[error(transparent)]
    配置情報(#[from] 配置情報のコマンドの生成Error),
}
