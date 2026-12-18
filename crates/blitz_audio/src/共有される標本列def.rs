//! @explain @purpose @contract @see 共有される標本列: 音の波形の標本の列を、複製せず `Arc` で共有して読むために包む値(判断1・判断7)。
//! 音の波形は主スレッドから音を出すスレッドへ渡り、行ごとに約290KBある。渡すたびに標本をコピーしないよう、標本の列は1つの実体を `Arc` で共有する。
//! `M不変Data` の型が持てる共有ポインタは `M共有される不変Data` を名乗る型を指す `Arc` だけなので、標本の列をこの型で包む(設計オントロジー 2.5.3 の共通の法則3)。

use blitz_design::M共有される不変Data;

/// @explain 共有される標本列とは、チャンネルを交互に並べた16ビットの整数の標本の列を、`Arc` で共有して読む1つの実体として包んだもののことである。
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct 共有される標本列 {
    標本列: Vec<i16>,
}

impl M共有される不変Data for 共有される標本列 {}

impl 共有される標本列 {
    pub(crate) fn new(標本列: Vec<i16>) -> Self {
        Self { 標本列 }
    }

    pub(crate) fn 標本列(&self) -> &[i16] {
        &self.標本列
    }
}
