//! 自動露出の回帰テストが共有する準備。正の相対輝度を作る。

#![allow(clippy::unwrap_used)]

use crate::自動露出::正の相対輝度;

pub(crate) fn 正の輝度(値: f32) -> 正の相対輝度 {
    正の相対輝度::try_new(値).unwrap()
}
