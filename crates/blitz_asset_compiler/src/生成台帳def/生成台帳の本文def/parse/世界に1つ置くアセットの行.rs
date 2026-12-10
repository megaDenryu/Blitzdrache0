//! 世界に1つ置くアセットの行の一覧を、形だけ検査する工程。受け取るのは番号付きの行の一覧であり、
//! 値は返さない。台帳を読む次の焼きは、この行を受け入れて焼き直しの判定には使わないためである。

use super::super::super::error::生成台帳の読み書きError;
use super::super::super::内容ハッシュdef::内容ハッシュ;
use super::super::世界に1つ置くアセットの欄;
use super::行の種類ごとの一覧def::番号付きの行;

pub(super) fn check行一覧(行一覧: &[番号付きの行]) -> Result<(), 生成台帳の読み書きError> {
    for (行番号, 行) in 行一覧 {
        if 行.trim().is_empty() {
            continue;
        }
        check一行(*行番号, 行)?;
    }
    Ok(())
}

fn check一行(行番号: usize, 行: &str) -> Result<(), 生成台帳の読み書きError> {
    let 不正な行エラー = || 生成台帳の読み書きError::行を読めない { 行番号, 内容: 行.to_string() };
    let 欄一覧: Vec<&str> = 行.split_whitespace().collect();
    let [名前, _, ハッシュの文字列] = 欄一覧.as_slice() else {
        return Err(不正な行エラー());
    };
    if *名前 != 世界に1つ置くアセットの欄 {
        return Err(不正な行エラー());
    }
    内容ハッシュ::from十六進の文字列(ハッシュの文字列).ok_or_else(不正な行エラー)?;
    Ok(())
}
