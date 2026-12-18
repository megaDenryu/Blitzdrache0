//! @explain コピー結果: 再ベイク先から再生が読む出力先へコピーする段が、何を行ったか。
//! 2つの場合を、呼び手が `match` で書き分ける。

use std::time::Duration;

use blitz_design::{MValueObject, M不変Data};

/// @explain コピー結果とは、コピーする段が、生成台帳が同じだったので何もコピーしなかったか、ファイルをコピーした(置き換えた件数と所要時間を持つ)かのことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::再生の層の実装def) enum コピー結果 {
    生成台帳が同じなのでコピーしなかった,
    /// @explain 置き換えるか足したファイルがあった。
    コピーした {
        /// @explain 置き換えるか足したファイルの数(生成台帳を含み、消したファイルは含まない)。
        件数: usize,
        /// @explain コピーする段が、台帳の比べからコピーし終えるまでにかかった時間。
        所要時間: Duration,
    },
}
impl M不変Data for コピー結果 {}
impl MValueObject for コピー結果 {}

impl コピー結果 {
    /// @explain コピーしたときだけ、「ベイク結果をコピーした: <件数>件・<秒>秒」をログへ書く。再生を始める前の書き出しも、再生中の再ベイクも、コピーしたときは同じ行を書く。
    pub(in crate::再生の層の実装def) fn コピーしたときはログへ書く(&self) {
        if let Self::コピーした { 件数, 所要時間 } = self {
            log::info!("[blitz_editor] ベイク結果をコピーした: {件数}件・{:.3}秒", 所要時間.as_secs_f64());
        }
    }
}
