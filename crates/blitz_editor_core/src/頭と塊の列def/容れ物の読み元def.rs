//! 容れ物の読み方が読むバイトの並びの出どころ。メモリの上のバイト列と、読むために開いたファイルの2つであり、どちらも全体のバイト数を先に答え、求めたバイト数を新しく確保した配列へ読む。
//! 読み方は、求めるバイト数が残りに収まると確かめてから読む。ファイルは全部を1つの配列へ読まず、求めたぶんずつ読む。
//! 参照: `_doc/設計/モデル編集の道具のテクスチャと材質/境目の契約の設計.md`「判断4」の「読み方」。

use std::fs::File;
use std::io::{BufReader, ErrorKind, Read};

// 開いたファイルから読むときの読み込みの溜めの大きさ。小さな塊を多く並べたファイルでも、読む呼び出しを溜めの大きさごとに1回へまとめる。
const 読み込みの溜めのバイト数: usize = 1 << 20;

// 容れ物のバイトの並びの出どころ。
pub(super) trait 容れ物の読み元 {
    // 読み始める前の全体のバイト数。
    fn 全体のバイト数(&self) -> u64;
    // 続きのバイト数ぶんを、新しく確保した配列へ読む。
    fn try_読む(&mut self, バイト数: usize) -> std::io::Result<Vec<u8>>;
}

// メモリの上のバイト列の読み元。
pub(super) struct メモリの読み元<'バイト列> {
    バイト列: &'バイト列 [u8],
    位置: usize,
}

impl<'バイト列> メモリの読み元<'バイト列> {
    pub(super) fn fromバイト列(バイト列: &'バイト列 [u8]) -> Self {
        Self { バイト列, 位置: 0 }
    }
}

impl 容れ物の読み元 for メモリの読み元<'_> {
    fn 全体のバイト数(&self) -> u64 {
        u64::try_from(self.バイト列.len()).unwrap_or(u64::MAX)
    }

    fn try_読む(&mut self, バイト数: usize) -> std::io::Result<Vec<u8>> {
        let 終わり = self.位置.checked_add(バイト数).ok_or(ErrorKind::UnexpectedEof)?;
        let 読んだ = self.バイト列.get(self.位置..終わり).ok_or(ErrorKind::UnexpectedEof)?;
        self.位置 = 終わり;
        Ok(読んだ.to_vec())
    }
}

// 読むために開いたファイルの読み元。全体のバイト数は開いた同じファイルの値である。
pub(super) struct ファイルの読み元 {
    溜め: BufReader<File>,
    全体のバイト数: u64,
}

impl ファイルの読み元 {
    pub(super) fn try_fromファイル(ファイル: File) -> std::io::Result<Self> {
        let 全体のバイト数 = ファイル.metadata()?.len();
        Ok(Self {
            溜め: BufReader::with_capacity(読み込みの溜めのバイト数, ファイル),
            全体のバイト数,
        })
    }
}

impl 容れ物の読み元 for ファイルの読み元 {
    fn 全体のバイト数(&self) -> u64 {
        self.全体のバイト数
    }

    fn try_読む(&mut self, バイト数: usize) -> std::io::Result<Vec<u8>> {
        let mut 読んだ = vec![0u8; バイト数];
        self.溜め.read_exact(&mut 読んだ)?;
        Ok(読んだ)
    }
}
