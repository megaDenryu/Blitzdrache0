//! 場所巡りの通しの検収が返す型付きエラー。破れうる前提を選択肢で数え上げ、どの前提が破れたかを型で言う。
//!
//! xtaskは外部のクレートへ依存しないため、thiserrorを使わず手書きのenumと`Display`で書く。
//! 様式は`acceptance/error.rs`と`depth_prepass_cost/error.rs`に倣う。
//!
//! 検収の器の破れと判定の破れを選択肢で内包するのは、この入口が地図の生成と起動と判定を一続きに通すためである。
//! 3つを別の型で返すと、通す側が段ごとに変換を書くことになる。
//!
//! 生成器の起動とファイルの走査をここが持つのは、どちらも判定でも報告の読み取りでもないためである。
//! 生成器の破れを2つの選択肢で持つのは、同じ生成器の失敗でも、ソースを書き出す段と実行時形式へ焼く段では
//! 直す側が見る場所が違うためである。人が読む1文へ写すのは`display`が持つ。

#[path = "error/display.rs"]
mod display;

use blitz_file::絶対ディレクトリパス;

use crate::acceptance::{判定Error, 検収Error};
use crate::アセット生成器::生成器の起動Error;
use crate::ファイルごとの内容ハッシュの表::内容ハッシュの表の生成Error;

#[derive(Debug)]
pub(crate) enum 場所巡りの通しの検収Error {
    検収の器が破れた(検収Error),
    判定が破れた(判定Error),
    ソースの生成が失敗した(生成器の起動Error),
    実行時形式の焼き付けが失敗した(生成器の起動Error),
    遠景容量検収が失敗した(String),
    ソースを複写できなかった {
        元: 絶対ディレクトリパス,
        先: 絶対ディレクトリパス,
        誤り: std::io::Error,
    },
    検収用のルートを消せなかった {
        パス: 絶対ディレクトリパス,
        誤り: std::io::Error,
    },
    内容ハッシュの表を作れなかった(内容ハッシュの表の生成Error),
}

impl std::error::Error for 場所巡りの通しの検収Error {}

impl From<検収Error> for 場所巡りの通しの検収Error {
    fn from(破れ: 検収Error) -> Self {
        Self::検収の器が破れた(破れ)
    }
}

impl From<判定Error> for 場所巡りの通しの検収Error {
    fn from(破れ: 判定Error) -> Self {
        Self::判定が破れた(破れ)
    }
}

impl From<内容ハッシュの表の生成Error> for 場所巡りの通しの検収Error {
    fn from(破れ: 内容ハッシュの表の生成Error) -> Self {
        Self::内容ハッシュの表を作れなかった(破れ)
    }
}
