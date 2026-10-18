//! 最新版の複数材質シーンの焼いたバイト列を壊し、読取が型付きエラーで拒否することの検査の入口。壊す位置と壊す工程は子モジュールが持つ。
//! 参照: `_doc/設計/マルチマテリアルと材質境界.md`「入力契約と実行時形式(scene v4)」

#![allow(clippy::unwrap_used)]

#[path = "実行時シーンの複数材質tests/patch.rs"]
mod patch;
#[path = "実行時シーンの複数材質tests/test準備.rs"]
pub(crate) mod test準備;
#[path = "実行時シーンの複数材質tests/テクスチャの負の対照tests.rs"]
mod テクスチャの負の対照tests;
#[path = "実行時シーンの複数材質tests/材質test準備.rs"]
pub(crate) mod 材質test準備;
#[path = "実行時シーンの複数材質tests/材質スロットの負の対照tests.rs"]
mod 材質スロットの負の対照tests;
#[path = "実行時シーンの複数材質tests/材質特徴の負の対照tests.rs"]
mod 材質特徴の負の対照tests;

use crate::テストツール::実行時シーンの複数材質のバイト位置test準備 as 位置;
