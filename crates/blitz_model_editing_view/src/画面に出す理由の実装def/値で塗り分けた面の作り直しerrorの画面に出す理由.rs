//! 値で塗り分けた面の作り直しErrorの画面に出す理由。

use blitz_editor_view::{画面に出す理由, 画面の文};

use crate::値で塗り分けた面の作り直しError;

impl 画面に出す理由 for 値で塗り分けた面の作り直しError {
    fn 理由の文(&self) -> 画面の文 {
        match self {
            Self::値で塗り分けた面の頂点の数の超過 { .. } => 画面の文::from定数("メッシュが大きいので、値の色を重ねて見せられません。"),
        }
    }

    fn 次にすること(&self) -> Option<画面の文> {
        match self {
            Self::値で塗り分けた面の頂点の数の超過 { .. } => Some(画面の文::from定数("メッシュの面の数を減らしてください。")),
        }
    }
}
