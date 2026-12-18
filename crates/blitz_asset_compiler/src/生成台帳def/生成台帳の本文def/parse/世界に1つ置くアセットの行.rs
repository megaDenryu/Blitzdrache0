//! @purpose @contract 世界に1つ置くアセットの行の一覧を、安定IDから内容ハッシュへの対応表へ読む工程。受け取るのは番号付きの行の一覧、返すのは安定IDを鍵にした対応表である。
//! この行は焼き直しの判定に使わない。読むのは、前回のベイクから持ち越す声が、前回の台帳に記録した内容ハッシュを今回の台帳へ写すためである。

use std::collections::BTreeMap;

use blitz_engine::アセットID;

use super::super::super::error::生成台帳の読み書きError;
use super::super::super::内容ハッシュdef::内容ハッシュ;
use super::super::世界に1つ置くアセットの欄;
use super::行の種類ごとの一覧def::番号付きの行;

pub(super) fn try_parse行一覧(行一覧: &[番号付きの行]) -> Result<BTreeMap<アセットID, 内容ハッシュ>, 生成台帳の読み書きError> {
    let mut 内容ハッシュmap = BTreeMap::new();
    for (行番号, 行) in 行一覧 {
        if 行.trim().is_empty() {
            continue;
        }
        let (id, ハッシュ) = try_parse1行(*行番号, 行)?;
        内容ハッシュmap.insert(id, ハッシュ);
    }
    Ok(内容ハッシュmap)
}

fn try_parse1行(行番号: usize, 行: &str) -> Result<(アセットID, 内容ハッシュ), 生成台帳の読み書きError> {
    let 不正な行エラー = || 生成台帳の読み書きError::行を読めない { 行番号, 内容: 行.to_string() };
    let 欄一覧: Vec<&str> = 行.split_whitespace().collect();
    let [名前, idの文字列, ハッシュの文字列] = 欄一覧.as_slice() else {
        return Err(不正な行エラー());
    };
    if *名前 != 世界に1つ置くアセットの欄 {
        return Err(不正な行エラー());
    }
    let id = アセットID::try_new(idの文字列).map_err(|_| 不正な行エラー())?;
    let ハッシュ = 内容ハッシュ::from十六進の文字列(ハッシュの文字列).ok_or_else(不正な行エラー)?;
    Ok((id, ハッシュ))
}
