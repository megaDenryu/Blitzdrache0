//! @explain @purpose 局所可視性補正の検収エラーを人が読む1文へ写すトレイト実装。選択肢ごとに、どの前提がどう破れたかを出す。
//! 実装を型の定義と分けるのは、外部トレイトの実装が型自身の持ち物とは別の軸であるためである。

use std::fmt;

use super::局所可視性補正の検収Error;

impl fmt::Display for 局所可視性補正の検収Error {
    fn fmt(&self, 書き手: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::検収の器が破れた(破れ) => write!(書き手, "{破れ}"),
            Self::判定が破れた(破れ) => write!(書き手, "{破れ}"),
            Self::目視見本世界を用意できなかった(破れ) => write!(書き手, "{破れ}"),
            Self::間接照明の検収世界のアセットを生成できなかった => {
                write!(書き手, "間接照明の検収世界のアセット生成に失敗した")
            }
        }
    }
}
