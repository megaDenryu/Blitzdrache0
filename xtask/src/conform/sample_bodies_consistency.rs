//! 材質見本の立体の宣言が、正本と検収側の写しで同じ値であることの突き合わせ。受け取るのは無し(対象の宣言は
//! この表が持つ)、返すのは値が食い違った宣言の違反一覧である。
//!
//! シェーダー定数の写し検査と別に置くのは、こちらが1行1値でなく配列の宣言を丸ごと比べるためである。
//! 球の粗さの水準は8組の並びであり、1行1値の読み手では組の並びと個数の食い違いを捉えられない。
//!
//! 片方だけを直した食い違いは走らせても落ちない。検収は写しの粗さを報告の名前に使うだけであるため、
//! 正本が粗さを変えても検収は前の水準の名前で同じ球を報告し、誤った表が正しい形で出続ける。

use super::リポジトリの中のソースの読み手の定義::リポジトリの中のソースの読み手;
use std::path::{Path, PathBuf};

use super::error::規約検査Error;
use super::violation::違反;

const 正本パス: &str = "crates/blitz_asset_compiler/examples/generate_source_assets/terrain_visual_world/sample_bodies.rs";
const 写しパス: &str = "xtask/src/sample_world_region/sample_bodies.rs";

/// 突き合わせる宣言の名前。正本と写しで同じ名前を使うため、前置きは1つで足りる。
const 宣言名一覧: [&str; 3] = ["const 金属の色", "const 誘電体の色", "const 材質の水準一覧"];

pub fn try_全宣言を検査する(読み手: &リポジトリの中のソースの読み手) -> Result<Vec<違反>, 規約検査Error> {
    let 正本 = try_宣言の並ぶファイルを読む(読み手, 正本パス)?;
    let 写し = try_宣言の並ぶファイルを読む(読み手, 写しパス)?;
    let mut 違反一覧 = Vec::new();
    for 宣言名 in 宣言名一覧 {
        let 正本の値 = try_値を読む(&正本, 宣言名, 正本パス)?;
        let 写しの値 = try_値を読む(&写し, 宣言名, 写しパス)?;
        if 正本の値 != 写しの値 {
            違反一覧.push(違反::ファイル単位(PathBuf::from(写しパス), format!("{宣言名}の写しが正本と食い違う(正本{正本の値:?}・写し{写しの値:?}・正本は{正本パス})")));
        }
    }
    Ok(違反一覧)
}

fn try_宣言の並ぶファイルを読む(読み手: &リポジトリの中のソースの読み手, パス: &'static str) -> Result<String, 規約検査Error> {
    読み手.try_読む(Path::new(パス))
}

/// 宣言の等号から終端の`];`までに現れる数をすべて読む。等号より後だけを見るのは、型の`[f32; 3]`や
/// `[(f32, f32); 球の個数]`に含まれる数を値と取り違えないためである。
/// 宣言が見つからない場合を違反でなく失敗として扱うのは、宣言の消失を「一致した」と読み替えないためである。
fn try_値を読む(内容: &str, 宣言名: &'static str, パス: &'static str) -> Result<Vec<f64>, 規約検査Error> {
    let 開始 = 内容.find(宣言名).ok_or(規約検査Error::見本の宣言が無い { パス, 宣言名 })?;
    let 残り = &内容[開始..];
    let 等号の後 = 残り.find('=').ok_or(規約検査Error::見本の宣言に等号が無い { パス, 宣言名 })?;
    let 終端 = 残り[等号の後..].find("];").ok_or(規約検査Error::見本の宣言が閉じていない { パス, 宣言名 })?;
    try_数を集める(&残り[等号の後..等号の後 + 終端], 宣言名, パス)
}

fn try_数を集める(本文: &str, 宣言名: &'static str, パス: &'static str) -> Result<Vec<f64>, 規約検査Error> {
    let mut 一覧 = Vec::new();
    for 語 in 本文.split(|文字: char| !文字.is_ascii_digit() && 文字 != '.' && 文字 != '-') {
        if 語.is_empty() {
            continue;
        }
        一覧.push(語.parse::<f64>().map_err(|誤り| 規約検査Error::見本の宣言の値を数として読めない {
            パス, 宣言名, 文字列: 語.to_string(), 誤り
        })?);
    }
    if 一覧.is_empty() {
        return Err(規約検査Error::見本の宣言に値が1つも無い { パス, 宣言名 });
    }
    Ok(一覧)
}
