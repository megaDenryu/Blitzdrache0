//! 容れ物のファイルへ1回で書く件のバイト列の並び。件の頭と件の本体であり、件を1つだけ持つ容れ物の見出しの後ろの件と、自動保存のファイルの末尾へ足す件の両方がこの形で書く。塊と頭は列から借りたまま書き手へ渡す。
//! 末尾へ足す書き込みは、開いたファイルの今の長さが、前に書いたファイルの大きさと等しいときだけ件を書く。容れ物の読み手は最初の採れない件で止まるので、外から書き換えられて長さの変わったファイルの後ろへ足すと、足した件は正しくても全部読めないためである。sync_all は呼ばない。確かめの値で壊れた件を捨てて前の件まで読めるためである。
//! 参照: `_doc/設計/モデル編集の道具のテクスチャと材質/境目の契約の設計.md`「判断4」と「判断5」の「容れ物の種類の自動保存(V2)」「ディスクへ届ける処理」。

use std::fs::File;
use std::io::{BufWriter, Write};

use blitz_design::{MValueObject, M不変Data};

use super::件の本体def::件の本体;
use super::件の頭def::件の頭;
use crate::{塊の識別子, 頭と塊の列};

// 末尾へ足す書き込みの溜めの大きさ。小さな塊を多く並べた件でも、書き込みの呼び出しを溜めの大きさごとに1回へまとめる。
const 書き込みの溜めのバイト数: usize = 1 << 20;

// 件の頭と件の本体のバイト列の並び。
pub(crate) struct 書く件<'列> {
    件の頭: [u8; 件の頭::バイト数],
    本体: 件の本体<'列>,
}

impl<'列> 書く件<'列> {
    // 前の件に無い識別子の塊と、列の目録を書く件。前の件にあるかが常に偽なら、件を1つだけ持つ容れ物の件である。
    pub(crate) fn from頭と塊の列(列: &'列 頭と塊の列, 前の件にあるか: impl Fn(塊の識別子) -> bool) -> Self {
        let 本体 = 件の本体::from頭と塊の列(列, 前の件にあるか);
        Self {
            件の頭: 本体.to件の頭().toバイト列(),
            本体,
        }
    }

    // ファイルへ書く順のバイト列。件の頭の後ろに本体を並べる。
    pub(crate) fn iterバイト列(&self) -> impl Iterator<Item = &[u8]> {
        std::iter::once(self.件の頭.as_slice()).chain(self.本体.iterバイト列())
    }

    // 件の頭と本体を合わせたバイト数。
    pub(crate) fn 大きさ(&self) -> u64 {
        self.iterバイト列().map(|バイト列| u64::try_from(バイト列.len()).unwrap_or(u64::MAX)).fold(0, u64::saturating_add)
    }

    // この件が新しく書く塊の識別子。
    pub(crate) fn iter新しい塊の識別子(&self) -> impl Iterator<Item = 塊の識別子> {
        self.本体.iter新しい塊の識別子()
    }

    // 末尾へ書き足す形で開いたファイルの今の長さが、前に書いた長さと等しいときだけ、件を末尾へ書く。違えば何も書かずに失敗を返す。
    pub(crate) fn try_長さを確かめて末尾へ書く(&self, ファイル: File, 前に書いた長さ: u64) -> std::io::Result<()> {
        let 今の長さ = ファイル.metadata()?.len();
        if 今の長さ != 前に書いた長さ {
            return Err(std::io::Error::other(ファイルの長さが違うError { 前に書いた長さ, 今の長さ }));
        }
        let mut 溜め = BufWriter::with_capacity(書き込みの溜めのバイト数, ファイル);
        for バイト列 in self.iterバイト列() {
            溜め.write_all(バイト列)?;
        }
        溜め.flush()
    }
}

// 末尾へ足す前に確かめたファイルの長さが、前に書いた長さと違ったこと。外から書き換えられたか戻されたファイルである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("容れ物のファイルの長さが {今の長さ} バイトであり、この起動が前に書いた {前に書いた長さ} バイトと違う。外から書き換えられたので、末尾へ足さない")]
struct ファイルの長さが違うError {
    前に書いた長さ: u64,
    今の長さ: u64,
}

impl M不変Data for ファイルの長さが違うError {}
impl MValueObject for ファイルの長さが違うError {}
