//! アニメーションクリップを整数の時刻のキーから作るときの失敗型。どのジョイントのどの成分のチャンネルで破れたかを持ち、どのキーかはチャンネルの生成Errorが持つ。

use super::trsの成分kind::TRSの成分Kind;
use super::キーフレームのチャンネルの生成error::チャンネルの生成Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum アニメーションクリップの生成Error {
    #[error("アニメーションクリップの長さが1フリック以上でない")]
    長さが正でない,
    #[error("ジョイント{ジョイント添字}の{成分:?}のチャンネルが不変条件を破る: {理由}")]
    チャンネルの破れ { ジョイント添字: usize, 成分: TRSの成分Kind, 理由: チャンネルの生成Error },
}
