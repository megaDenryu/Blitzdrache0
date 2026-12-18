//! @explain @see チャンク目録ソースの読込。チャンク世界がどの座標にどのアセットを置くかを宣言したテキストを
//! 検査済みの項目一覧へ変換する。実行時の版付きチャンク目録はこの一覧から作る。
//! 参照: `_doc/設計/チャンクストリーミング.md`「チャンク目録」

#[path = "チャンク目録ソースdef/entry.rs"]
mod entry;
#[path = "チャンク目録ソースdef/version.rs"]
mod version;

use blitz_engine::チャンク一辺;
use blitz_file::絶対ファイルパス;
pub use entry::チャンク目録ソース項目;

use crate::error::{アセットのコンパイルError, チャンク目録のコンパイルError};

/// @explain ソース目録1本を読んだ結果。世界で共有する一辺と、座標ごとの項目一覧を持つ。
pub struct チャンク目録ソース {
    チャンク一辺: チャンク一辺,
    項目一覧: Vec<チャンク目録ソース項目>,
}

impl チャンク目録ソース {
    /// @explain 書き出す世界の一辺と項目一覧から作る。本文の4欄の規則は `try_to本文` で確認する。
    pub fn from一辺と項目list(チャンク一辺: チャンク一辺, 項目の並び: Vec<チャンク目録ソース項目>) -> Self {
        Self {
            チャンク一辺, 項目一覧: 項目の並び
        }
    }

    /// @explain @contract 最新の形式宣言と、空白区切りの4欄の行を書く。空白を含む識別子やパスは、読み手と同じ行の検査で失敗する。
    pub fn try_to本文(&self) -> Result<String, アセットのコンパイルError> {
        let mut 本文 = version::to最新の宣言行(self.チャンク一辺);
        for (添字, 項目) in self.項目一覧.iter().enumerate() {
            let 行 = format!("{} {} {} {}", 項目.チャンク().x(), 項目.チャンク().z(), 項目.アセット(), 項目.ソース相対パス());
            チャンク目録ソース項目::try_from行(添字 + 2, &行)?;
            本文.push_str(&行);
            本文.push('\n');
        }
        Ok(本文)
    }

    pub fn 一辺(&self) -> チャンク一辺 {
        self.チャンク一辺
    }

    pub fn 項目一覧(self) -> Vec<チャンク目録ソース項目> {
        self.項目一覧
    }
}

pub fn try_チャンク目録ソースを読み込む(ファイル: &絶対ファイルパス) -> Result<チャンク目録ソース, アセットのコンパイルError> {
    let 内容 = ファイル.try_read文字列().map_err(|エラー| チャンク目録のコンパイルError::ファイル読込失敗(format!("{ファイル}: {エラー}")))?;
    let mut 行一覧 = 内容.lines().enumerate();
    let (_, 宣言行) = 行一覧.next().ok_or_else(|| チャンク目録のコンパイルError::形式宣言不正("形式宣言の行が無い".to_string()))?;
    let チャンク一辺 = version::try_to最新の一辺(宣言行)?;

    let mut 結果 = Vec::new();
    for (添字, 行) in 行一覧 {
        if 行.trim().is_empty() {
            continue;
        }
        結果.push(チャンク目録ソース項目::try_from行(添字 + 1, 行)?);
    }
    Ok(チャンク目録ソース { チャンク一辺, 項目一覧: 結果 })
}
