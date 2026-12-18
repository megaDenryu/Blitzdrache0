//! @explain 保存先の書き換えErrorの画面に出す理由。

use crate::{画面に出す理由, 画面の案内};
use blitz_editor_core::保存先の書き換えError;

impl 画面に出す理由 for 保存先の書き換えError {
    fn 画面への案内(&self) -> 画面の案内 {
        match self {
            Self::結果をまだ反映していない明示の保存がある => 画面の案内::from定数("書いている途中の保存があります。", "保存が終わるまで待ってから、もう一度操作してください。"),
        }
    }
}
