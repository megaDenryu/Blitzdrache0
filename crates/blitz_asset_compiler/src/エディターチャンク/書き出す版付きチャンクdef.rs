//! @explain @purpose 版付きのJSONを書き出す値。編集モデルの変換は呼び出し側が行い、この型は読み手と同じ欄と版だけを持つ。

use blitz_file::ファイル名;
use serde::Serialize;

use super::{整形済みJSONへの変換Error, 書き出す散布の群};

/// @coupled 読み手と共有する、書き出す形式版の値。
pub const エディターチャンクソースに書く形式版: u32 = super::source::エディターチャンクソースの現在の形式版;
const _: () = assert!(エディターチャンクソースに書く形式版 == 5);

#[derive(Debug, Serialize)]
pub struct 書き出す版付きチャンク {
    形式版: u32,
    高さ格子: String,
    地表材質の重み格子: String,
    散布の群一覧: Vec<書き出す散布の群>,
}

impl 書き出す版付きチャンク {
    /// @explain ファイルはチャンクのJSONと同じディレクトリに置く。散布の初期値は空である。2つのファイル名を取り違えないよう、呼ぶのはチャンクの素材のファイルだけであり、公開しない。
    pub(crate) fn from高さ格子と地表材質の重み格子(高さ格子: ファイル名, 地表材質の重み格子: ファイル名) -> Self {
        Self {
            形式版: エディターチャンクソースに書く形式版,
            高さ格子: 高さ格子.to_string(),
            地表材質の重み格子: 地表材質の重み格子.to_string(),
            散布の群一覧: Vec::new(),
        }
    }

    #[must_use]
    pub fn with散布の群list(self, 散布の群list: Vec<書き出す散布の群>) -> Self {
        Self { 散布の群一覧: 散布の群list, ..self }
    }

    /// @explain 最後に改行を1つ付けたUTF-8のJSONを返す。ファイルへの書き込みは呼び出し側が行う。
    pub fn try_to整形済みjson(&self) -> Result<Vec<u8>, 整形済みJSONへの変換Error> {
        let mut バイト列 = serde_json::to_vec_pretty(self).map_err(整形済みJSONへの変換Error::from原因)?;
        バイト列.push(b'\n');
        Ok(バイト列)
    }
}
