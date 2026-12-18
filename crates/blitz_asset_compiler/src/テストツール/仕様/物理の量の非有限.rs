//! @explain @contract @see 物理の量を作る関数が、非数と無限大を型付きエラーで拒み、有限の値は受け入れることを確認する。
//!
//! 表の1行は関数1つの1つの引数であり、見本を足すときは `見本list` へ1行を足す。
//! 参照: `_doc/設計/エンジンのAPI/blitz_asset_compilerのAPI.md`「4.1 高さ格子ファイル」

use blitz_math::メートル;
use blitz_terrain_bake::{高さ格子, 高さ格子諸元};

use crate::テストツール::テストディレクトリtest準備::{作り直す, 直下のファイル};
use crate::実行時形式へのコンパイル::{建物の入口方向, 建物の入口方向の生成Error};
use crate::建物の格子のソース::建物の入口方向ソース;
use crate::高さ格子のソース形式::{ヘッダー長, 高さ格子を格納する, 高さ格子ファイルのreadError};
use crate::高さ格子のファイル;

struct 物理の量の見本 {
    名前: &'static str,
    拒まれたか: Box<dyn Fn(f32) -> bool>,   // 非有限の値で作ろうとしたとき、その関数が理由に合う型付きエラーを返すか
    受け入れたか: Box<dyn Fn(f32) -> bool>, // 有限の値で作ろうとしたとき、その関数が Ok を返すか
}

fn 見本<成果: 'static, エラー: 'static>(名前: &'static str, 作る: fn(f32) -> Result<成果, エラー>, 理由に合うか: fn(&エラー) -> bool) -> 物理の量の見本 {
    物理の量の見本 {
        名前,
        拒まれたか: Box::new(move |値| matches!(作る(値), Err(ref エラー) if 理由に合うか(エラー))),
        受け入れたか: Box::new(move |値| 作る(値).is_ok()),
    }
}

// @explain 本体の先頭の高さだけを入力の値にした高さ格子ファイルを一時ディレクトリへ書き、読み込みの結果を返す。
fn 先頭の高さを入力にした高さ格子ファイルを読む(高さ: f32) -> Result<高さ格子, 高さ格子ファイルのreadError> {
    let 諸元 = 高さ格子諸元::try_new(2, 1, 4.0).unwrap_or_else(|エラー| panic!("{エラー}"));
    let 標本数 = usize::try_from(諸元.標本数()).unwrap_or_else(|エラー| panic!("{エラー}"));
    let 格子 = 高さ格子::try_new(諸元, vec![メートル::new(0.0); 標本数]).unwrap_or_else(|エラー| panic!("{エラー}"));
    let mut バイト列 = 高さ格子を格納する(&格子);
    バイト列[ヘッダー長..ヘッダー長 + 4].copy_from_slice(&高さ.to_le_bytes());
    let ディレクトリ = 作り直す("物理の量の非有限_高さ格子");
    let ファイル = 直下のファイル(&ディレクトリ, "非有限の高さ.heightgrid");
    ファイル.try_一時ファイル経由で書き込む(&バイト列).unwrap_or_else(|エラー| panic!("{エラー}"));
    let 読み込みの結果 = 高さ格子のファイル::from宣言したファイル(ファイル).try_読み込む();
    ディレクトリ.try_中身ごと消す().unwrap_or_else(|エラー| panic!("{エラー}"));
    読み込みの結果
}

#[rustfmt::skip]
fn 見本list() -> Vec<物理の量の見本> {
    vec![
        見本("建物の入口方向::try_with_x", |値| 建物の入口方向::default().try_with_x(値), |エラー| matches!(エラー, 建物の入口方向の生成Error::X成分が非有限 { .. })),
        見本("建物の入口方向::try_with_z", |値| 建物の入口方向::default().try_with_z(値), |エラー| matches!(エラー, 建物の入口方向の生成Error::Z成分が非有限 { .. })),
        見本("建物の入口方向ソース::try_with_x", |値| 建物の入口方向ソース::default().try_with_x(値), |エラー| matches!(エラー, 建物の入口方向の生成Error::X成分が非有限 { .. })),
        見本("建物の入口方向ソース::try_with_z", |値| 建物の入口方向ソース::default().try_with_z(値), |エラー| matches!(エラー, 建物の入口方向の生成Error::Z成分が非有限 { .. })),
        見本("高さ格子ファイルの読み込み の高さ", 先頭の高さを入力にした高さ格子ファイルを読む, |エラー| matches!(エラー, 高さ格子ファイルのreadError::値が不正(_))),
    ]
}

// @see 参照: `_doc/設計/エンジンのAPI/blitz_asset_compilerのAPI.md`「4.1 高さ格子ファイル」と「5.2 建物の格子ソース」
#[test]
fn 物理の量を作る関数は非有限の値を拒む() {
    let mut 失敗一覧 = Vec::new();
    for 見本 in 見本list() {
        for 入力 in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            if !(見本.拒まれたか)(入力) {
                失敗一覧.push(format!("見本「{}」: 入力{入力}を拒まなかった", 見本.名前));
            }
        }
        for 入力 in [0.0, 1.0, -2.5] {
            if !(見本.受け入れたか)(入力) {
                失敗一覧.push(format!("見本「{}」: 有限の入力{入力}を受け入れなかった", 見本.名前));
            }
        }
    }
    assert!(失敗一覧.is_empty(), "{}", 失敗一覧.join("\n"));
}
