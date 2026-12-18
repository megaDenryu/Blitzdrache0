//! @explain @purpose 増分の鍵の検査が共通して使う材料。検査ごとの専用ディレクトリと、カタログの依存一覧が持つ形(生のパス)でファイルを置く関数を持つ。
//!
//! 鍵の反証(単位テストの側)と鍵の決定性(回帰テストの側)が同じ材料を使うため、ここが所有して貸す。

#![allow(clippy::unwrap_used)]

use std::path::PathBuf;

use blitz_file::絶対ディレクトリパス;

pub(crate) const 同じ中身: &[u8] = b"height grid bytes";

/// @explain @purpose 検査ごとに専用のディレクトリを作り直す。同時に走る他の検査とファイルを取り合わないためである。
pub(crate) fn 作り直した検査用ディレクトリ(検査名: &str) -> 絶対ディレクトリパス {
    crate::テストツール::テストディレクトリtest準備::作り直す(&format!("generation_ledger_digest_{検査名}"))
}

/// @explain @coupled ディレクトリの直下へファイルを置き、カタログの依存一覧が持つ形(生のパス)で返す。
pub(crate) fn ファイルを置く(ディレクトリ: &絶対ディレクトリパス, 名前: &str, 中身: &[u8]) -> PathBuf {
    let ファイル = crate::テストツール::テストディレクトリtest準備::直下のファイル(ディレクトリ, 名前);
    ファイル.try_親のディレクトリを作って一時ファイル経由で書き込む(中身).unwrap();
    ファイル.外部の道具へ渡すパス().to_path_buf()
}
