//! 件数と要素の最小バイト数の積を確保前に調べてから、要素を1件ずつ読んで列にする。

use super::super::scene::bytes::読取位置;
use super::プレハブの実行時形式の読み書きError;

pub(super) fn try_列を読む<T>(
    入力: &mut 読取位置<'_>,
    要素の最小長: usize,
    mut try_要素を読む: impl FnMut(&mut 読取位置<'_>) -> Result<T, プレハブの実行時形式の読み書きError>,
) -> Result<Vec<T>, プレハブの実行時形式の読み書きError> {
    let 件数 = 入力.try_件数(要素の最小長)?;
    let mut 列 = Vec::with_capacity(件数);
    for _ in 0..件数 {
        列.push(try_要素を読む(入力)?);
    }
    Ok(列)
}
