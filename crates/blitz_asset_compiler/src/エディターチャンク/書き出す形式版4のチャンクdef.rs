//! 形式版4のJSONを書き出す値。編集モデルの変換は呼び出し側が行い、この型は読み手と同じ欄と版だけを持つ。

use blitz_file::ファイル名;
use serde::Serialize;

use super::{書き出す建物配置, 書き出す散布の群, 整形済みJSONへの変換Error};
use crate::建物の格子ソース;

/// 読み手と共有する、書き出す形式版の値。
pub const エディターチャンクソースに書く形式版: u32 = super::source::エディターチャンクソースの現在の形式版;
const _: () = assert!(エディターチャンクソースに書く形式版 == 4);

/// 書き出す形式版4のチャンクとは、高さ・重みのファイル名と建物・散布を持つ、直列化のための値である。
#[derive(Debug, Serialize)]
pub struct 書き出す形式版4のチャンク {
    形式版: u32,
    高さ格子: String,
    地表材質の重み格子: String,
    建物配置一覧: Vec<書き出す建物配置>,
    建物の格子一覧: Vec<建物の格子ソース>,
    散布の群一覧: Vec<書き出す散布の群>,
}

impl 書き出す形式版4のチャンク {
    /// ファイルはチャンクのJSONと同じディレクトリに置く。建物と散布の初期値は空である。2つのファイル名を取り違えないよう、呼ぶのはチャンクの素材のファイルだけであり、公開しない。
    pub(crate) fn from高さ格子と地表材質の重み格子(高さ格子: ファイル名, 地表材質の重み格子: ファイル名) -> Self {
        Self {
            形式版: エディターチャンクソースに書く形式版,
            高さ格子: 高さ格子.to_string(),
            地表材質の重み格子: 地表材質の重み格子.to_string(),
            建物配置一覧: Vec::new(),
            建物の格子一覧: Vec::new(),
            散布の群一覧: Vec::new(),
        }
    }

    /// 配置識別子が互いに異なる建物配置の並びを持つ。
    #[must_use]
    pub fn with建物配置list(self, 建物配置list: Vec<書き出す建物配置>) -> Self {
        Self {
            建物配置一覧: 建物配置list, ..self
        }
    }

    /// このチャンクの建物配置が参照する格子の定義を埋め込む。
    #[must_use]
    pub fn with建物の格子list(self, 建物の格子list: Vec<建物の格子ソース>) -> Self {
        Self {
            建物の格子一覧: 建物の格子list, ..self
        }
    }

    /// 植生定義ごとにまとめた個体の群を持つ。
    #[must_use]
    pub fn with散布の群list(self, 散布の群list: Vec<書き出す散布の群>) -> Self {
        Self {
            散布の群一覧: 散布の群list, ..self
        }
    }

    /// 最後に改行を1つ付けたUTF-8のJSONを返す。ファイルへの書き込みは呼び出し側が行う。
    pub fn try_to整形済みjson(&self) -> Result<Vec<u8>, 整形済みJSONへの変換Error> {
        let mut バイト列 = serde_json::to_vec_pretty(self).map_err(整形済みJSONへの変換Error::from原因)?;
        バイト列.push(b'\n');
        Ok(バイト列)
    }
}
