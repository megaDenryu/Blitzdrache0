//! `cargo xtask contract-check` の入口。検証の手順「生成した型の照合」として、型を生成するクレートごとに、`contract-export` と同じ実行ファイルの出力と、`editor_browser/src/生成/` の下のディスクの写しを比べる。
//!
//! 1つでも違うか無ければ、違うファイルを全部並べ、`cargo xtask contract-export` で生成し直すよう案内して失敗で終わる。Rust の型を変えて生成し直し忘れた古い写しで、ブラウザ側の型検査が通ってしまうのを防ぐ。
//! 照合した件数を表示する。ブラウザ側の型検査より前に走らせる。editor_server の契約ファイルは見ない(editor_server のテストが鮮度を確かめる)。
//! 参照: `_doc/設計/エディターのWeb配信基盤の第2段の実装の設計.md`「検証の手順」。

use std::process::ExitCode;

use blitz_file::絶対ファイルパス;

use crate::リポジトリのパス::リポジトリの中の木を組み立てる;
use crate::契約の書き出し::型を生成するクレート::{型の本文の生成Error, 型を生成するクレートの一覧};

pub fn 生成した型をディスクの写しと照合する() -> ExitCode {
    match try_全部のクレートを照合する() {
        Ok(食い違うファイルlist) if 食い違うファイルlist.is_empty() => {
            println!("[xtask] contract-check: 成功(照合したファイル{}件)", 型を生成するクレートの一覧.len());
            ExitCode::SUCCESS
        }
        Ok(食い違うファイルlist) => {
            for 生成物 in &食い違うファイルlist {
                eprintln!("[xtask] contract-check: {生成物} が Rust の型から生成した本文と違うか、無い");
            }
            eprintln!(
                "[xtask] contract-check: 生成した型{}件のうち{}件が古い。リポジトリの根で `cargo xtask contract-export` を実行して生成し直し、生成物をコミットする",
                型を生成するクレートの一覧.len(),
                食い違うファイルlist.len()
            );
            ExitCode::FAILURE
        }
        Err(失敗) => {
            eprintln!("[xtask] contract-check: {失敗}");
            ExitCode::FAILURE
        }
    }
}

// 一覧のクレートを全部照合し、本文がディスクの写しと違うか、写しが無い生成物を返す。途中で違いが見つかっても、残りも照合する。
fn try_全部のクレートを照合する() -> Result<Vec<絶対ファイルパス>, 型の本文の生成Error> {
    let リポジトリ = リポジトリの中の木を組み立てる();
    let mut 食い違うファイルlist = Vec::new();
    for クレート in &型を生成するクレートの一覧 {
        println!("[xtask] contract-check: {} の型の本文を生成して照合する", クレート.クレートの名前());
        let 本文 = クレート.try_本文を出させる(リポジトリ.このディレクトリ())?;
        let 生成物 = クレート.try_生成物のパス(&リポジトリ)?;
        if 生成物.try_文字列として読む().ok().as_deref() != Some(本文.as_str()) {
            食い違うファイルlist.push(生成物);
        }
    }
    Ok(食い違うファイルlist)
}
