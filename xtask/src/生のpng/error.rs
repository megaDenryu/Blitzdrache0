//! @purpose @external 目視用の絵への変換が返す型付きエラー。破れうる前提を選択肢で数え上げ、どの前提が破れたかを型で言う。
//!
//! xtaskは外部のクレートへ依存しないため、thiserrorを使わず手書きのenumと`Display`で書く。
//! 様式は`acceptance/error.rs`に倣う。
//!
//! 変換ツールの起動を「起こせなかった」と「失敗して終わった」に分けるのは、直す側が見る場所が違うためである。
//! 前者はImageMagickが実行環境に入っておらず、後者は渡した寸法か生バイト列が食い違っている。

use blitz_file::絶対ファイルパス;

#[derive(Debug)]
pub enum 目視用の絵への変換Error {
    読み戻し寸法を読めなかった { 寸法のパス: 絶対ファイルパス, 誤り: std::io::Error },
    変換ツールを起こせなかった { 誤り: std::io::Error },
    変換ツールが失敗して終わった { 終了状態: String },
    絵が書かれていない { 絵のパス: 絶対ファイルパス }, // 変換ツールが成功を返したのに絵のファイルが無い
}

impl std::error::Error for 目視用の絵への変換Error {}

impl std::fmt::Display for 目視用の絵への変換Error {
    fn fmt(&self, 書き手: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::読み戻し寸法を読めなかった { 寸法のパス, 誤り } => {
                write!(書き手, "読み戻し寸法({寸法のパス})を読めなかった: {誤り}")
            }
            Self::変換ツールを起こせなかった { 誤り } => {
                write!(書き手, "ImageMagickを起動できなかった: {誤り}")
            }
            Self::変換ツールが失敗して終わった { 終了状態 } => {
                write!(書き手, "ImageMagickが{終了状態}で失敗した")
            }
            Self::絵が書かれていない { 絵のパス } => {
                write!(書き手, "ImageMagickが成功を返したのに{絵のパス}が無い")
            }
        }
    }
}
