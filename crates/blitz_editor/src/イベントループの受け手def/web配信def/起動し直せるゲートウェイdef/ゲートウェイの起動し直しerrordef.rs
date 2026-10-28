//! ゲートウェイの起動し直しError: 起動し直せるゲートウェイが、ゲートウェイを起動し直せなかった理由。ゲートウェイの待ち受けを始められなかった理由と、起動に要る Web の画面の置き場を用意できていなかった理由の区別を持つ。

use blitz_editor_core::ルートの生成Error;
use blitz_editor_gateway::ゲートウェイの起動Error;
use thiserror::Error;

/// ゲートウェイの起動し直しErrorとは、ゲートウェイを起動し直せなかった理由のことである。
#[derive(Debug, Error)]
pub(crate) enum ゲートウェイの起動し直しError {
    #[error("Web の画面の置き場を、実行ファイルの置き場から求められなかった: {0}")]
    画面の置き場を求められなかった(ルートの生成Error),
    #[error("{0}")]
    ゲートウェイを始められなかった(#[from] ゲートウェイの起動Error),
}
