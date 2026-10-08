//! 保存の内容の読み進め: 保存の内容のバイト列を先頭から読み、まだ読んでいない残りを持つ値。保存の形の読み取りとチャンクの区画の読み進めが、固定の長さの並びと長さを指定したバイト列を同じメソッドで読む。

use blitz_design::M工程;

// 保存の内容の読み進めとは、保存の内容のバイト列のうち、まだ読んでいない残りのことである。読むたびに残りが先頭から短くなる。
pub(crate) struct 保存の内容の読み進め<'内容> {
    残り: &'内容 [u8],
}

impl M工程 for 保存の内容の読み進め<'_> {}

impl<'内容> 保存の内容の読み進め<'内容> {
    pub(crate) fn 先頭から読み始める(バイト列: &'内容 [u8]) -> Self {
        Self { 残り: バイト列 }
    }

    // 先頭の N バイトを読む。残りが足りなければ無く、残りは変えない。
    pub(super) fn 固定の長さを読む<const N: usize>(&mut self) -> Option<[u8; N]> {
        let (先頭, 残り) = self.残り.split_first_chunk::<N>()?;
        self.残り = 残り;
        Some(*先頭)
    }

    // 先頭の長さバイトを読む。残りが足りなければ無く、残りは変えない。
    pub(super) fn 長さを指定して読む(&mut self, 長さ: usize) -> Option<&'内容 [u8]> {
        let 先頭 = self.残り.get(..長さ)?;
        self.残り = &self.残り[長さ..];
        Some(先頭)
    }

    // まだ読んでいない残りを全部読む。
    pub(super) fn 残りを全部読む(&mut self) -> &'内容 [u8] {
        std::mem::take(&mut self.残り)
    }

    pub(super) fn 読み終えたか(&self) -> bool {
        self.残り.is_empty()
    }

    // まだ読んでいない残りのバイト数。
    pub(super) fn 残りの長さ(&self) -> usize {
        self.残り.len()
    }
}
