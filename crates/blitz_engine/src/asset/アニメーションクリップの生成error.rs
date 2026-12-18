//! @explain アニメーションクリップを整数の時刻のキーから作るときに返すエラー型。長さの検証は、生成関数へ渡す前のクリップの時刻の範囲の生成Errorが担う。どのジョイントのどの成分のチャンネルに問題があるかを持ち、どのキーかはチャンネルの生成Errorが持つ。

use super::trsの成分kind::TRSの成分Kind;
use super::キーフレームのチャンネルの生成error::チャンネルの生成Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum アニメーションクリップの生成Error {
    #[error("ジョイント{ジョイント添字}の{成分:?}のチャンネルが不変条件を満たさない: {理由}")]
    チャンネル不正 {
        ジョイント添字: usize, 成分: TRSの成分Kind, 理由: チャンネルの生成Error
    },
}
