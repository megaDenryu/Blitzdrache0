//! 容れ物のファイルへ1回で書く件のバイト列の列。件の頭と件の本体であり、件を1つだけ持つ容れ物の見出しの後ろの件と、自動保存のファイルの末尾へ足す件の両方がこの形で書く。塊と頭は列から借りたまま書き手へ渡す。
//! 末尾へ足すときは、保存先が `容れ物に書いた塊` でファイルの長さを確かめる。この型は件のバイト列を書いてバッファを流し、`sync_all` で件をディスクへ届ける。
//! 件を組まずに件の大きさだけを計算する `calc大きさ` は、自動保存が末尾へ足すかを決めるときに使い、確かめの値を計算しない。
//! 参照: `_doc/設計/モデル編集の保存と開く速さ/開く読み方の実装の設計.md`「判断5」。

use std::fs::File;
use std::io::{BufWriter, Write};

use super::to長さのu64;
use super::件の本体def::件の本体;
use super::件の頭def::件の頭;
use crate::{塊の識別子, 頭と塊の列};

// 末尾へ足す書き込みバッファの大きさ。小さな塊を多く並べた件でも、書き込みの呼び出しをバッファの大きさごとに1回へまとめる。
const 書き込みバッファのバイト数: usize = 1 << 20;

// 件の頭と件の本体のバイト列の列。
pub(crate) struct 書く件<'列> {
    件の頭: [u8; 件の頭::バイト数],
    本体: 件の本体<'列>,
}

impl<'列> 書く件<'列> {
    // 前の件に無い識別子の塊と、列の目録を書く件。`前の件にあるか` が常に偽なら、件を1つだけ持つ容れ物の件である。
    pub(crate) fn from頭と塊の列(列: &'列 頭と塊の列, 前の件にあるか: impl Fn(塊の識別子) -> bool) -> Self {
        let 本体 = 件の本体::from頭と塊の列(列, 前の件にあるか);
        Self {
            件の頭: 本体.to件の頭().toバイト列(),
            本体,
        }
    }

    // `from頭と塊の列` で組む件のバイト数。件を組まず、確かめの値も計算しない。
    pub(crate) fn calc大きさ(列: &'列 頭と塊の列, 前の件にあるか: impl Fn(塊の識別子) -> bool) -> u64 {
        to長さのu64(件の頭::バイト数).saturating_add(件の本体::calc大きさ(列, 前の件にあるか))
    }

    // ファイルへ書く順のバイト列。件の頭の後ろに本体を並べる。
    pub(crate) fn iterバイト列(&self) -> impl Iterator<Item = &[u8]> {
        std::iter::once(self.件の頭.as_slice()).chain(self.本体.iterバイト列())
    }

    // 件の頭と本体を合わせたバイト数。
    pub(crate) fn 大きさ(&self) -> u64 {
        self.iterバイト列().map(|バイト列| to長さのu64(バイト列.len())).fold(0, u64::saturating_add)
    }

    // この件が新しく書く塊の識別子。
    pub(crate) fn iter新しい塊の識別子(&self) -> impl Iterator<Item = 塊の識別子> {
        self.本体.iter新しい塊の識別子()
    }

    // 末尾へ件を書いてバッファを流し、sync_all でディスクへ届ける。
    pub(crate) fn try_writeファイルの末尾へ(&self, ファイル: File) -> std::io::Result<()> {
        let mut バッファ = BufWriter::with_capacity(書き込みバッファのバイト数, ファイル);
        for バイト列 in self.iterバイト列() {
            バッファ.write_all(バイト列)?;
        }
        バッファ.flush()?;
        バッファ.get_ref().sync_all()
    }
}
