//! ゲートウェイの起動し直しError: 起動し直せるゲートウェイが、ゲートウェイを起動し直せなかった理由。ゲートウェイの待ち受けを始められなかった理由と、起動に要る Web の画面フォルダーを用意できていなかった理由の区別を持つ。

use blitz_editor_core::ルートの生成Error;
use blitz_editor_gateway::ゲートウェイの起動Error;
use blitz_editor_view::{画面に出す理由, 画面の文, 画面の理由};
use thiserror::Error;

use crate::誤りを画面の理由にするdef::誤りを画面の理由にする;

/// ゲートウェイの起動し直しErrorとは、ゲートウェイを起動し直せなかった理由のことである。
#[derive(Debug, Error)]
pub(crate) enum ゲートウェイの起動し直しError {
    #[error("Web の画面フォルダーを、実行ファイルのフォルダーから求められなかった: {0}")]
    画面のフォルダーを求められなかった(ルートの生成Error),
    #[error("{0}")]
    ゲートウェイを起動できなかった(#[from] ゲートウェイの起動Error),
}

impl ゲートウェイの起動し直しError {
    fn to画面の理由(&self) -> 画面の理由 {
        match self {
            Self::画面のフォルダーを求められなかった(_) => 画面の理由::from想定外の失敗(self),
            Self::ゲートウェイを起動できなかった(理由) => 理由.to画面の理由(),
        }
    }
}

impl 画面に出す理由 for ゲートウェイの起動し直しError {
    fn 理由の文(&self) -> 画面の文 {
        self.to画面の理由().理由の文()
    }

    fn 次にすること(&self) -> Option<画面の文> {
        self.to画面の理由().次にすること()
    }
}
