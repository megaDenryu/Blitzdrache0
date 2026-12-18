//! @explain 書き出しの報告: 書き出しが、どの見た目のプレハブをどう書いたかと、プロジェクトの中で識別子を読めなかったプレハブのファイル。

use crate::{書き出しの項目, 読めなかったプレハブ};

/// @explain 書き出しの報告とは、書き出しの項目の列と、識別子を読めずに飛ばしたプレハブのファイルの列の組のことである。
#[derive(Debug, Clone, PartialEq)]
pub struct 書き出しの報告 {
    項目list: Vec<書き出しの項目>,
    読めなかったプレハブlist: Vec<読めなかったプレハブ>,
}

impl 書き出しの報告 {
    pub(crate) fn from項目listと読めなかったプレハブlist(項目list: Vec<書き出しの項目>, 読めなかったプレハブlist: Vec<読めなかったプレハブ>) -> Self {
        Self {
            項目list, 読めなかったプレハブlist
        }
    }

    /// @explain 標準出力へ出す報告の行。項目ごとの行と、読めなかったプレハブの行を並べる。
    pub fn to報告の行list(&self) -> Vec<String> {
        let 項目の行 = self.項目list.iter().map(書き出しの項目::to報告の行);
        let 読めなかった行 = self.読めなかったプレハブlist.iter().map(|読めなかった| format!("識別子を読めずに飛ばしたプレハブ: {}: {}", 読めなかった.位置(), 読めなかった.理由()));
        項目の行.chain(読めなかった行).collect()
    }
}
