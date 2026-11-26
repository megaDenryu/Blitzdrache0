//! メモリ上のバイト列か開いたファイルから、指定された範囲だけを読む。ファイルの範囲は開いた時点の長さで定め、途中で終端に達したときは件を採れない理由として返す。

use std::collections::TryReserveError;
use std::convert::Infallible;
use std::fs::File;
use std::io::{ErrorKind, Read, Seek, SeekFrom};

use super::バイト数をu64へ変換する;
use super::ファイル内の範囲def::ファイル内の範囲;

pub(super) enum 件の読み込みの中断<入出力> {
    内容不備,
    メモリを確保できない,
    入出力(入出力),
}

impl<入出力> From<TryReserveError> for 件の読み込みの中断<入出力> {
    fn from(_: TryReserveError) -> Self {
        Self::メモリを確保できない
    }
}

pub(super) trait 容れ物の読み元 {
    type 入出力Error;
    const バッファを使う: bool = false;

    fn 長さ(&self) -> u64;
    fn try_read指定位置から(&mut self, 位置: u64, 書き込み先: &mut [u8]) -> Result<(), 件の読み込みの中断<Self::入出力Error>>;

    fn try_read固定バイト列<const バイト数: usize>(&mut self, 位置: u64) -> Result<[u8; バイト数], 件の読み込みの中断<Self::入出力Error>> {
        let mut 読んだバイト列 = [0; バイト数];
        self.try_read指定位置から(位置, &mut 読んだバイト列)?;
        Ok(読んだバイト列)
    }

    fn try_read指定範囲(&mut self, 範囲: ファイル内の範囲) -> Result<Vec<u8>, 件の読み込みの中断<Self::入出力Error>> {
        if 範囲.終わり() > self.長さ() {
            return Err(件の読み込みの中断::内容不備);
        }
        let mut バイト列 = try_範囲に合う配列(範囲)?;
        self.try_read指定位置から(範囲.先頭(), &mut バイト列)?;
        Ok(バイト列)
    }
}

pub(super) fn try_範囲に合う配列<入出力>(範囲: ファイル内の範囲) -> Result<Vec<u8>, 件の読み込みの中断<入出力>> {
    let バイト数 = usize::try_from(範囲.長さ()).map_err(|_| 件の読み込みの中断::メモリを確保できない)?;
    let mut バイト列 = Vec::new();
    バイト列.try_reserve_exact(バイト数)?;
    バイト列.resize(バイト数, 0);
    Ok(バイト列)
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
        バイト数をu64へ変換する(self.0.len())
    }

    fn try_read指定位置から(&mut self, 位置: u64, 書き込み先: &mut [u8]) -> Result<(), 件の読み込みの中断<Infallible>> {
        let 先頭 = usize::try_from(位置).map_err(|_| 件の読み込みの中断::内容不備)?;
        let 読んだバイト列 = self.0.get(先頭..).and_then(|残り| 残り.get(..書き込み先.len())).ok_or(件の読み込みの中断::内容不備)?;
        書き込み先.copy_from_slice(読んだバイト列);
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
        Ok(Self {
            ファイル, 長さ, 読み込み位置: None
        })
    }
}

impl 容れ物の読み元 for ファイルの読み元 {
    type 入出力Error = std::io::Error;
    const バッファを使う: bool = true;

    fn 長さ(&self) -> u64 {
        self.長さ
    }

    fn try_read指定位置から(&mut self, 位置: u64, 書き込み先: &mut [u8]) -> Result<(), 件の読み込みの中断<Self::入出力Error>> {
        let 終わり = 位置.checked_add(バイト数をu64へ変換する(書き込み先.len())).filter(|終わり| *終わり <= self.長さ).ok_or(件の読み込みの中断::内容不備)?;
        if self.読み込み位置.take() != Some(位置) {
            self.ファイル.seek(SeekFrom::Start(位置)).map_err(件の読み込みの中断::入出力)?;
        }
        match self.ファイル.read_exact(書き込み先) {
            Ok(()) => {
                self.読み込み位置 = Some(終わり);
                Ok(())
            }
            Err(エラー) if エラー.kind() == ErrorKind::UnexpectedEof => Err(件の読み込みの中断::内容不備),
            Err(エラー) => Err(件の読み込みの中断::入出力(エラー)),
        }
    }
}
