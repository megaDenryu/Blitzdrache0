//! @explain 変換済みのチャンクのソースと、コンパイラが読む目録を書く。

use blitz_asset_compiler::{チャンク目録ソース, 世界のソースのパス};
use blitz_chunk_editing_core::世界の区画割り;

use crate::シーンのファイルの書き出しError;
use crate::区画割りからエンジンのチャンク一辺を作る::区画割りからエンジンのチャンク一辺を作る;
use crate::変換したチャンクdef::変換したチャンク;

pub(super) fn try_to目録の本文(区画割り: 世界の区画割り, チャンクlist: &[変換したチャンク]) -> Result<String, シーンのファイルの書き出しError> {
    let 一辺 = 区画割りからエンジンのチャンク一辺を作る(区画割り);
    let 項目list = チャンクlist.iter().map(変換したチャンク::to目録の項目).collect();
    チャンク目録ソース::from一辺と項目list(一辺, 項目list).try_to本文().map_err(シーンのファイルの書き出しError::目録を作れなかった)
}

pub(super) fn try_writeソース(ソース: &世界のソースのパス, 目録の本文: &str, チャンクlist: &[変換したチャンク]) -> Result<(), シーンのファイルの書き出しError> {
    for チャンク in チャンクlist {
        チャンク.try_writeチャンクのファイル()?;
    }
    let 目録のファイル = ソース.チャンク目録ソース();
    目録のファイル
        .try_親のディレクトリを作って一時ファイル経由で書き込む(目録の本文.as_bytes())
        .map_err(|原因| シーンのファイルの書き出しError::ソースを書けなかった {
            ファイル: 目録のファイル.clone(), 原因
        })
}
