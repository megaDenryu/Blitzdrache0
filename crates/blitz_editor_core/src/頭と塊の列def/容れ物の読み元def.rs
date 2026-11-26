//! メモリ上のバイト列か開いたファイルから、指定された範囲だけを読む。ファイルの範囲は開いた時点の長さで定め、途中で終端に達したときは件を採らない理由として返す。

use std::convert::Infallible;
use std::fs::File;
use std::io::{ErrorKind, Read, Seek, SeekFrom};
use std::ops::Range;

use super::to長さのu64;

pub(super) enum 件の読みの中断<入出力> {
    採らない,
    入出力(入出力),
}

pub(super) trait 容れ物の読み元 {
    type 入出力Error;

    fn 長さ(&self) -> u64;
    fn try_位置から読む(&mut self, 位置: u64, 書き込み先: &mut [u8]) -> Result<(), 件の読みの中断<Self::入出力Error>>;

    fn try_配列を読む<const バイト数: usize>(&mut self, 位置: u64) -> Result<[u8; バイト数], 件の読みの中断<Self::入出力Error>> {
        let mut 読んだ = [0; バイト数];
        self.try_位置から読む(位置, &mut 読んだ)?;
        Ok(読んだ)
    }

    fn try_範囲を読む(&mut self, 範囲: Range<u64>) -> Result<Vec<u8>, 件の読みの中断<Self::入出力Error>> {
        if 範囲.end > self.長さ() {
            return Err(件の読みの中断::採らない);
        }
        let バイト数 = 範囲.end.checked_sub(範囲.start).and_then(|長さ| usize::try_from(長さ).ok()).ok_or(件の読みの中断::採らない)?;
        let mut 読んだ = Vec::new();
        読んだ.try_reserve_exact(バイト数).map_err(|_| 件の読みの中断::採らない)?;
        読んだ.resize(バイト数, 0);
        self.try_位置から読む(範囲.start, &mut 読んだ)?;
        Ok(読んだ)
    }
}

pub(super) struct メモリの読み元<'バイト列>(&'バイト列 [u8]);

impl<'バイト列> メモリの読み元<'バイト列> {
    pub(super) fn fromバイト列(バイト列: &'バイト列 [u8]) -> Self {
        Self(バイト列)
    }
}

impl 容れ物の読み元 for メモリの読み元<'_> {
    type 入出力Error = Infallible;

    fn 長さ(&self) -> u64 {
        to長さのu64(self.0.len())
    }

    fn try_位置から読む(&mut self, 位置: u64, 書き込み先: &mut [u8]) -> Result<(), 件の読みの中断<Infallible>> {
        let 先頭 = usize::try_from(位置).map_err(|_| 件の読みの中断::採らない)?;
        let 読んだ = self.0.get(先頭..).and_then(|残り| 残り.get(..書き込み先.len())).ok_or(件の読みの中断::採らない)?;
        書き込み先.copy_from_slice(読んだ);
        Ok(())
    }
}

pub(super) struct ファイルの読み元 {
    ファイル: File,
    長さ: u64,
    読み込み位置: Option<u64>,
}

impl ファイルの読み元 {
    pub(super) fn try_fromファイル(ファイル: File) -> std::io::Result<Self> {
        let 長さ = ファイル.metadata()?.len();
        Ok(Self { ファイル, 長さ, 読み込み位置: None })
    }
}

impl 容れ物の読み元 for ファイルの読み元 {
    type 入出力Error = std::io::Error;

    fn 長さ(&self) -> u64 {
        self.長さ
    }

    fn try_位置から読む(&mut self, 位置: u64, 書き込み先: &mut [u8]) -> Result<(), 件の読みの中断<Self::入出力Error>> {
        let 終わり = 位置.checked_add(to長さのu64(書き込み先.len())).filter(|終わり| *終わり <= self.長さ).ok_or(件の読みの中断::採らない)?;
        if self.読み込み位置.take() != Some(位置) {
            self.ファイル.seek(SeekFrom::Start(位置)).map_err(件の読みの中断::入出力)?;
        }
        match self.ファイル.read_exact(書き込み先) {
            Ok(()) => {
                self.読み込み位置 = Some(終わり);
                Ok(())
            }
            Err(エラー) if エラー.kind() == ErrorKind::UnexpectedEof => Err(件の読みの中断::採らない),
            Err(エラー) => Err(件の読みの中断::入出力(エラー)),
        }
    }
}
