//! 遠景の固定構図を採る工程ごとの失敗。
//!
//! 採取を読む段の破れ(器の破れ)と、絵から採った数へ課した判定の破れを別の選択肢で持つのは、直す側が見る場所が
//! 違うためである。前者はファイルを採り直せば直り、後者は絵に写った陰影そのものの退行である。
//! 1つの型へ束ねるのは、この入口が構築と採取と読み取りと判定を一続きに通すためである。
//!
//! 人が読む1文へ写すのは`display`が持つ。

#[path = "error/display.rs"]
mod display;
#[path = "error/採取の読み取りerrordef.rs"]
mod 採取の読み取りerrordef;

use blitz_file::絶対ファイルパス;

pub(in crate::遠景) use 採取の読み取りerrordef::採取の読み取りError;

use crate::acceptance::判定Error;

#[derive(Debug)]
pub(super) enum 遠景構図の検収Error {
    引数が不正(String),
    構築が失敗した(crate::リリースビルド::計測用の構築Error),
    描画検収が失敗した(crate::acceptance::検収Error),
    由来を書けなかった { パス: 絶対ファイルパス, 誤り: std::io::Error },
    再撮影が一致しない(&'static str),
    構図契約が失敗した(String),
    対照の焼き付けが失敗した(crate::場所巡りのゲーム::error::場所巡りの通しの検収Error), // 絵を採る前、散布の対照を焼く工程の破れ
    採取を読めなかった(採取の読み取りError),                                             // 採った絵と由来のファイルを読む段の破れ。10の前提を`採取の読み取りError`が数え上げる
    判定が破れた(判定Error),                                                             // 絵から採った数へ課した判定の破れ。破れの形を`判定Error`が数え上げる
}

impl From<crate::リリースビルド::計測用の構築Error> for 遠景構図の検収Error {
    fn from(理由: crate::リリースビルド::計測用の構築Error) -> Self {
        Self::構築が失敗した(理由)
    }
}

impl From<crate::acceptance::検収Error> for 遠景構図の検収Error {
    fn from(理由: crate::acceptance::検収Error) -> Self {
        Self::描画検収が失敗した(理由)
    }
}

impl From<採取の読み取りError> for 遠景構図の検収Error {
    fn from(破れ: 採取の読み取りError) -> Self {
        Self::採取を読めなかった(破れ)
    }
}

/// 判定の破れを遠景の検収エラーへ載せる境界。判定の側は自分がこの入口の一部であることを知らずに破れだけを返す。
impl From<判定Error> for 遠景構図の検収Error {
    fn from(破れ: 判定Error) -> Self {
        Self::判定が破れた(破れ)
    }
}

impl std::error::Error for 遠景構図の検収Error {}
