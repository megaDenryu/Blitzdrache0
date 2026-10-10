//! マテリアル台帳の読み書き。触れるパスは`編集データディレクトリ`が導く1ファイルだけである
//! (切り出しの根拠: 触れるフィールドが限定された操作の分離。参照: CLAUDE.md「切り出しの根拠義務」第3項)。

use super::編集データディレクトリdef::編集データディレクトリ;
use super::jsonの入出力::{try_json構造体を保存する, try_json構造体を読む};
use crate::resource::マテリアル台帳;
use crate::storage::{保存要求Error, 読み込みError};

pub(super) fn try_読む(ディレクトリ: &編集データディレクトリ) -> Result<Option<マテリアル台帳>, 読み込みError> {
    try_json構造体を読む(ディレクトリ.マテリアル台帳のファイル())
}

pub(super) fn try_検証して保存する(ディレクトリ: &編集データディレクトリ, データ: マテリアル台帳) -> Result<(), 保存要求Error> {
    データ.check()?;
    try_json構造体を保存する(ディレクトリ.マテリアル台帳のファイル(), &データ)
}
