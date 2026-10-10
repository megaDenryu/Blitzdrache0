//! 建物定義が使う部品のソースを解決し、各部品の実体の境界箱を読む。

use blitz_assembly::{部品ID, 部品の境界箱};
use blitz_file::絶対ファイルパス;

use super::super::definition_material::建物定義の材料;
use super::super::error::建物外形カタログの構築Error;
use crate::asset_layout::ソースルート;
use crate::loader::部品のglTFのファイル;

pub(super) struct 部品の外形 {
    pub(super) 識別子: 部品ID,
    pub(super) 境界箱: 部品の境界箱,
}

/// 宣言した部品のソースがファイルとして無ければ、どの建物定義のどのファイルかを名指して失敗させる。
/// glTFの読み取りの失敗へ任せないのは、宣言の破れと部品の中身の破れを受け手が区別できるようにするためである。
pub(super) fn try_部品のファイル一覧を参照する(部品のソースルート: &ソースルート, 材料: &建物定義の材料) -> Result<Vec<絶対ファイルパス>, 建物外形カタログの構築Error> {
    材料
        .由来
        .部品一覧()
        .iter()
        .map(|部品| {
            let 建物定義 = || 材料.識別子の文字列().to_string();
            let ファイル = 部品のソースルート.try_宣言したソースのファイル(部品.ソース()).map_err(|原因| 建物外形カタログの構築Error::部品カタログを組み立てられない {
                建物定義: 建物定義(), 原因: 原因.to_string()
            })?;
            if ファイル.在るか() {
                return Ok(ファイル);
            }
            Err(建物外形カタログの構築Error::部品ソースが無い { 建物定義: 建物定義(), ファイル })
        })
        .collect()
}

pub(super) fn try_部品の外形一覧を読む(ファイル一覧: &[絶対ファイルパス], 材料: &建物定義の材料) -> Result<Vec<部品の外形>, 建物外形カタログの構築Error> {
    ファイル一覧
        .iter()
        .map(|ソースのファイル| {
            let ファイル = 部品のglTFのファイル::new(ソースのファイル);
            match (ファイル.try_to部品id(), ファイル.try_境界箱を読み取る()) {
                (Ok(識別子), Ok(境界箱)) => Ok(部品の外形 { 識別子, 境界箱 }),
                (Err(原因), _) | (_, Err(原因)) => Err(建物外形カタログの構築Error::部品カタログを組み立てられない {
                    建物定義: 材料.識別子の文字列().to_string(),
                    原因: 原因.to_string(),
                }),
            }
        })
        .collect()
}
