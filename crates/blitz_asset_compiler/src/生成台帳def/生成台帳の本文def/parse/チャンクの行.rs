//! @explain チャンク座標ごとの行(チャンクの行とチャンクの中身の行)の一覧を、座標から内容ハッシュへの対応表へ読む工程。受け取るのは番号付きの行の一覧と行の先頭の欄名、
//! 返すのは座標を鍵にした対応表である。チャンクの中身の行は、形だけを検査するときに `check行一覧` を通る。

use std::collections::BTreeMap;

use blitz_engine::チャンク座標;

use super::super::super::error::生成台帳の読み書きError;
use super::super::super::内容ハッシュdef::内容ハッシュ;
use super::行の種類ごとの一覧def::番号付きの行;

/// @explain 形式宣言と見出しが占める行数。見出しより後ろの行の行番号はこの次から始まる。
pub(super) const 見出しが占める行数: usize = 5;

pub(super) fn try_座標ごとの行一覧を読む(行一覧: &[番号付きの行], 欄名: &str) -> Result<BTreeMap<チャンク座標, 内容ハッシュ>, 生成台帳の読み書きError> {
    let mut 記録 = BTreeMap::new();
    for (行番号, 行) in 行一覧 {
        if 行.trim().is_empty() {
            continue;
        }
        let (座標, ハッシュ) = try_一行を読む(*行番号, 行, 欄名)?;
        記録.insert(座標, ハッシュ);
    }
    Ok(記録)
}

/// @explain 行の形だけを検査し、値は返さない。台帳を読む次の焼きがこの行を使わないためである。
pub(super) fn check座標ごとの行一覧(行一覧: &[番号付きの行], 欄名: &str) -> Result<(), 生成台帳の読み書きError> {
    try_座標ごとの行一覧を読む(行一覧, 欄名).map(|_| ())
}

fn try_一行を読む(行番号: usize, 行: &str, 欄名: &str) -> Result<(チャンク座標, 内容ハッシュ), 生成台帳の読み書きError> {
    let 欄一覧: Vec<&str> = 行.split_whitespace().collect();
    let 不正な行エラー = || 生成台帳の読み書きError::行を読めない { 行番号, 内容: 行.to_string() };
    let [名前, 東の文字列, 南の文字列, ハッシュの文字列] = 欄一覧.as_slice() else {
        return Err(不正な行エラー());
    };
    let (Ok(東), Ok(南)) = (東の文字列.parse::<i32>(), 南の文字列.parse::<i32>()) else {
        return Err(不正な行エラー());
    };
    if *名前 != 欄名 {
        return Err(不正な行エラー());
    }
    let ハッシュ = 内容ハッシュ::from十六進の文字列(ハッシュの文字列).ok_or_else(不正な行エラー)?;
    Ok((チャンク座標::new(東, 南), ハッシュ))
}
