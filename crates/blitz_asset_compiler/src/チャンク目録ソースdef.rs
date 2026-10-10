//! チャンク目録ソースの読込。チャンク世界がどの座標にどのアセットを置くかを宣言したテキストを
//! 検証済みの項目一覧へ変換する。実行時の版付きチャンク目録はこの一覧から作る。
//! 参照: `_doc/設計/チャンクストリーミング.md`「チャンク目録」

#[path = "チャンク目録ソースdef/entry.rs"]
mod entry;
#[path = "チャンク目録ソースdef/version.rs"]
mod version;

use blitz_engine::チャンク一辺;
use blitz_file::絶対ファイルパス;
pub use entry::チャンク目録ソース項目;

use crate::error::{アセットのコンパイルError, チャンク目録のコンパイルError};

/// ソース目録1本を読んだ結果。世界で共有する一辺と、座標ごとの項目一覧を持つ。
pub struct チャンク目録ソース {
    チャンク一辺: チャンク一辺,
    項目一覧: Vec<チャンク目録ソース項目>,
}

impl チャンク目録ソース {
    pub fn 一辺(&self) -> チャンク一辺 {
        self.チャンク一辺
    }

    pub fn 項目一覧(self) -> Vec<チャンク目録ソース項目> {
        self.項目一覧
    }
}

pub fn try_チャンク目録ソースを読み込む(ファイル: &絶対ファイルパス) -> Result<チャンク目録ソース, アセットのコンパイルError> {
    let 内容 = ファイル.try_文字列として読む().map_err(|誤り| アセットのコンパイルError::ファイル読込失敗(format!("{ファイル}: {誤り}")))?;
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
