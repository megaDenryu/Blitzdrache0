//! @explain 保存の内容の読み進め: 保存の内容のバイト列を先頭から読み、まだ読んでいない残りを持つ値。保存の形の読み取りとチャンクの区画の読み進めが、固定長のバイト配列と長さを指定したバイト列を同じメソッドで読む。

// @proof 保存の内容の読み進めとは、保存の内容のバイト列のうち、まだ読んでいない残りのことである。読むたびに残りが先頭から短くなる。
pub(crate) struct 保存の内容の読み進め<'内容> {
    残り: &'内容 [u8],
}

impl<'内容> 保存の内容の読み進め<'内容> {
    pub(crate) fn fromバイト列(バイト列: &'内容 [u8]) -> Self {
        Self { 残り: バイト列 }
    }

    // @explain 先頭の N バイトを読む。残りが足りなければ無く、残りは変えない。
    pub(super) fn 固定長のバイト列を切り出す<const N: usize>(&mut self) -> Option<[u8; N]> {
        let (先頭, 残り) = self.残り.split_first_chunk::<N>()?;
        self.残り = 残り;
        Some(*先頭)
    }

    // @explain 先頭の長さバイトを読む。残りが足りなければ無く、残りは変えない。
    pub(super) fn 指定した長さのバイト列を切り出す(&mut self, 長さ: usize) -> Option<&'内容 [u8]> {
        let 先頭 = self.残り.get(..長さ)?;
        self.残り = &self.残り[長さ..];
        Some(先頭)
    }

    // @explain 残りを全部切り出す。切り出した後の残りは空になる。
    pub(super) fn 残りを切り出す(&mut self) -> &'内容 [u8] {
        std::mem::take(&mut self.残り)
    }

    pub(super) fn 読み終えたか(&self) -> bool {
        self.残り.is_empty()
    }

    // @explain まだ読んでいない残りのバイト数。
    pub(super) fn 残りの長さ(&self) -> usize {
        self.残り.len()
    }
}
