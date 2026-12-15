//! 保存先の書き換えErrorの画面に出す理由。

use blitz_editor_core::保存先の書き換えError;

use crate::{画面に出す理由, 画面の文};

impl 画面に出す理由 for 保存先の書き換えError {
    fn 理由の文(&self) -> 画面の文 {
        match self {
            Self::結果をまだ反映していない明示の保存がある => 画面の文::from定数("書いている途中の保存があります。"),
        }
    }

    fn 次にすること(&self) -> Option<画面の文> {
        match self {
            Self::結果をまだ反映していない明示の保存がある => Some(画面の文::from定数("保存が終わるまで待ってから、もう一度操作してください。")),
        }
    }
}
