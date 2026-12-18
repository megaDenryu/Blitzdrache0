//! @purpose @explain @external @contract ファイルの中身から計算したハッシュと、計算に足したバイト数。大きさと最終更新時刻が控えと違ったときに中身で外からの書き換えを判定する際、中身が控えと同じかを比べるために使う。
//! 計算の途中の状態を持つので、容れ物の末尾へ足した後は、足したバイト列だけを足して、ファイル全体を読み直さずに足した後のハッシュを更新できる。
//! 足したバイト数は、ハッシュを計算した中身の大きさである。今のファイルの大きさがこれと違えば、中身を読まずに中身が違うと分かる(`外の書き換えの判定.rs` の大きさの段)。ハッシュを作るどの経路でも足したバイト列から数えるので、控えが確かな大きさと最終更新時刻を持たないときも、中身の大きさは分かる。
//! ハッシュはプロセスの中でだけ比べ、保存しない。標準ライブラリの `DefaultHasher` は、同じプロセスの中では同じ入力に同じ値を返し、バイト列を何回に分けて足しても、つなげて1回で足したときと同じ値になる。
//! 前提: 中身が違うのに値が同じになる確率は 2^-64 程度であり、外の書き換えを見逃す確率として無視する。

use std::hash::{DefaultHasher, Hasher};
use std::io::Read;

use blitz_design::M不変Data;

// @explain ファイルの全部を1つの配列へ読まずに、この大きさずつ読んで足す。
const 読み込みバッファの大きさ: usize = 64 * 1024;

/// @proof 中身のハッシュとは、ファイルの先頭から今までに足したバイト列から計算した、プロセスの中でだけ比べる値と、足したバイト数の組のことである。
#[derive(Debug, Clone)]
pub(crate) struct 中身のハッシュ {
    ハッシュ計算機: DefaultHasher,
    足したバイト数: usize,
}

impl M不変Data for 中身のハッシュ {}

impl 中身のハッシュ {
    // @explain バイト列の列を先頭から順に足したハッシュ。
    pub(crate) fn fromバイト列iter<'a>(バイト列iter: impl IntoIterator<Item = &'a [u8]>) -> Self {
        Self {
            ハッシュ計算機: DefaultHasher::new(),
            足したバイト数: 0,
        }
        .withバイト列iterを足した(バイト列iter)
    }

    // @explain 開いたファイルの今の位置から終わりまでを少しずつ読んで足したハッシュ。足したバイト数が読んだバイト数である。
    pub(crate) fn try_from読み手(読み手: &mut impl Read) -> std::io::Result<Self> {
        let mut 足したもの = Self::fromバイト列iter(std::iter::empty());
        let mut バッファ = vec![0u8; 読み込みバッファの大きさ];
        loop {
            let 読めた数 = 読み手.read(&mut バッファ)?;
            let Some(読めた分) = バッファ.get(..読めた数).filter(|読めた分| !読めた分.is_empty()) else {
                return Ok(足したもの);
            };
            足したもの = 足したもの.withバイト列iterを足した([読めた分]);
        }
    }

    // @explain 後ろへバイト列の列を足したハッシュ。容れ物の末尾へ足した保存単位を足すときに使う。
    #[must_use]
    pub(crate) fn withバイト列iterを足した<'a>(self, バイト列iter: impl IntoIterator<Item = &'a [u8]>) -> Self {
        let Self {
            mut ハッシュ計算機, mut 足したバイト数
        } = self;
        for バイト列 in バイト列iter {
            ハッシュ計算機.write(バイト列);
            足したバイト数 = 足したバイト数.saturating_add(バイト列.len());
        }
        Self { ハッシュ計算機, 足したバイト数 }
    }

    // @explain 2つのハッシュが同じ中身から計算したものか。足したバイト数も比べる。
    pub(crate) fn 同じ中身か(&self, 相手: &Self) -> bool {
        self.足したバイト数 == 相手.足したバイト数 && self.ハッシュ計算機.finish() == 相手.ハッシュ計算機.finish()
    }

    // @explain ハッシュを計算した中身の大きさが、ファイルのバイト数と同じか。
    pub(crate) fn 大きさが同じか(&self, バイト数: u64) -> bool {
        u64::try_from(self.足したバイト数).is_ok_and(|足した数| 足した数 == バイト数)
    }
}
