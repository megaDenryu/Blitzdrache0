//! 大域の置き方の変換Error: 大域の置き方から、どのチャンクの子になるかとチャンクの原点から測ったローカル変換を決められない理由。

use blitz_design::{MValueObject, M不変Data};
use blitz_prefab_editing_core::ローカル変換の生成Error;

/// 大域の置き方の変換Errorとは、大域の置き方から、入るチャンクとそのチャンクの原点から測ったローカル変換を決められない理由のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 大域の置き方の変換Error {
    /// 位置の成分が有限でない。
    #[error("置く位置の成分が有限でない")]
    位置が有限でない,
    /// 位置が、区画割りのどのチャンクにも入らない(世界の範囲の外)。
    #[error("置く位置が世界の範囲の外にある")]
    世界の外,
    /// チャンクの原点から測ったローカル変換を作れない(大きさが正でない)。
    #[error("置き方からローカル変換を作れない: {0}")]
    ローカル変換を作れない(#[from] ローカル変換の生成Error),
}

impl M不変Data for 大域の置き方の変換Error {}
impl MValueObject for 大域の置き方の変換Error {}
