//! アセットの識別子の表記と骨格への参照を、バイト数とUTF-8の文字列、関節の件数と骨の番号の列で読み書きする。

use super::super::scene::bytes::{書込先, 読取位置};
use super::列を読む::try_列を読む;
use super::プレハブの実行時形式の読み書きError;
use crate::asset::{アセットの識別子の表記, バイト列の読み書きError, 骨の番号, 骨格への参照};

pub(super) fn try_識別子の表記を読む(入力: &mut 読取位置<'_>) -> Result<アセットの識別子の表記, プレハブの実行時形式の読み書きError> {
    let 長さ = 入力.try_件数(1)?;
    let 表記 = std::str::from_utf8(入力.try_バイト列(長さ)?).map_err(|_| バイト列の読み書きError::不正な文字列)?;
    Ok(アセットの識別子の表記::try_new(表記.to_owned())?)
}

pub(super) fn try_識別子の表記を書く(出力: &mut 書込先, 表記: &アセットの識別子の表記) -> Result<(), バイト列の読み書きError> {
    let 表記 = 表記.as_str().as_bytes();
    出力.try_件数(表記.len())?;
    出力.バイト列(表記);
    Ok(())
}

pub(super) fn try_骨格への参照を読む(入力: &mut 読取位置<'_>) -> Result<骨格への参照, プレハブの実行時形式の読み書きError> {
    let 表記 = try_識別子の表記を読む(入力)?;
    let 関節の列 = try_列を読む(入力, size_of::<u32>(), |入力| Ok(骨の番号::new(入力.try_u32()?)))?;
    Ok(骨格への参照::try_new(表記, 関節の列)?)
}

pub(super) fn try_骨格への参照を書く(出力: &mut 書込先, 骨格: &骨格への参照) -> Result<(), バイト列の読み書きError> {
    try_識別子の表記を書く(出力, 骨格.表記())?;
    出力.try_件数(骨格.関節の列().len())?;
    for 骨 in 骨格.関節の列() {
        出力.u32(骨.番号());
    }
    Ok(())
}
