//! @explain エディターの停止エラーdef: 待機型のイベントループの中で、エディターを開けなかったか、開いた後の描画が失敗して止まった理由。

use thiserror::Error;

use super::エディターの描画エラーdef::エディターの描画Error;
use super::エディターの起動エラーdef::エディターの起動Error;

/// @explain エディターが止まった理由とは、エディターを開けなかったか、開いた後の描画が失敗したかのことである。
#[derive(Debug, Error)]
pub(crate) enum エディターの停止Error {
    #[error(transparent)]
    ランチャーが失敗した(#[from] crate::ブリッツランチャーdef::ランチャーError),
    #[error(transparent)]
    開けなかった(#[from] エディターの起動Error),
    #[error(transparent)]
    描画が失敗した(#[from] エディターの描画Error),
}
