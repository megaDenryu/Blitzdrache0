//! ファイルの中身から計算したハッシュ。大きさと最終更新時刻が控えと違ったときに中身で外からの書き換えを判定する際、中身が控えと同じかを比べるために使う。
//! 計算の途中の状態を持つので、容れ物の末尾へ足した後は、足したバイト列だけを足して、ファイル全体を読み直さずに足した後のハッシュを更新できる。
//! ハッシュはプロセスの中でだけ比べ、保存しない。標準ライブラリの `DefaultHasher` は、同じプロセスの中では同じ入力に同じ値を返し、バイト列を何回に分けて足しても、つなげて1回で足したときと同じ値になる。
//! 前提: 中身が違うのに値が同じになる確率は 2^-64 程度であり、外の書き換えを見逃す確率として無視する。

use std::hash::{DefaultHasher, Hasher};
use std::io::Read;

use blitz_design::M不変Data;

// ファイルの全部を1つの配列へ読まずに、この大きさずつ読んで足す。
const 読み込みバッファの大きさ: usize = 64 * 1024;

/// 中身のハッシュとは、ファイルの先頭から今までに足したバイト列から計算した、プロセスの中でだけ比べる値のことである。
#[derive(Debug, Clone)]
pub(crate) struct 中身のハッシュ {
    ハッシュ計算機: DefaultHasher,
}

impl M不変Data for 中身のハッシュ {}

impl 中身のハッシュ {
    // バイト列の列を先頭から順に足したハッシュ。
    pub(crate) fn fromバイト列iter<'a>(バイト列iter: impl IntoIterator<Item = &'a [u8]>) -> Self {
        Self {
            ハッシュ計算機: DefaultHasher::new(),
        }
        .withバイト列iterを足した(バイト列iter)
    }

    // 開いたファイルの今の位置から終わりまでを少しずつ読んで足したハッシュと、読んだバイト数。
    pub(crate) fn try_from読み手(読み手: &mut impl Read) -> std::io::Result<(Self, u64)> {
        let mut ハッシュ計算機 = DefaultHasher::new();
        let mut バッファ = vec![0u8; 読み込みバッファの大きさ];
        let mut 読んだバイト数: u64 = 0;
        loop {
            let 読めた数 = 読み手.read(&mut バッファ)?;
            let Some(読めた分) = バッファ.get(..読めた数).filter(|読めた分| !読めた分.is_empty()) else {
                return Ok((Self { ハッシュ計算機 }, 読んだバイト数));
            };
            ハッシュ計算機.write(読めた分);
            読んだバイト数 = 読んだバイト数.saturating_add(u64::try_from(読めた数).map_err(std::io::Error::other)?);
        }
    }

    // 後ろへバイト列の列を足したハッシュ。容れ物の末尾へ足した保存単位を足すときに使う。
    #[must_use]
    pub(crate) fn withバイト列iterを足した<'a>(self, バイト列iter: impl IntoIterator<Item = &'a [u8]>) -> Self {
        let mut ハッシュ計算機 = self.ハッシュ計算機;
        for バイト列 in バイト列iter {
            ハッシュ計算機.write(バイト列);
        }
        Self { ハッシュ計算機 }
    }

    // 2つのハッシュが同じ中身から計算したものか。
    pub(crate) fn 同じ中身か(&self, 相手: &Self) -> bool {
        self.ハッシュ計算機.finish() == 相手.ハッシュ計算機.finish()
    }
}
