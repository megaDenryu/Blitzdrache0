//! @contract @see @explain type-metrics と conform の型の分量の経過観察が、ファイル別の観測から型ごとの計測へ畳む集計の仕様。
//! 参照: `.claude/規約/検査とコード健康診断.md` の「機械的強制（変更禁止の設定）」の type-metrics。型ごとの宣言の件数・impl分散ファイル数・メソッド数を多い順に計測する
//! 参照: `_doc/設計/xtaskの検査器と道具の細かい仕様.md`「1. 規約の検査(cargo xtask conform)」
#![allow(clippy::unwrap_used)]

use std::path::PathBuf;

use crate::型の分量::取り込みの索引def::取り込みの索引;
use crate::型の分量::型の経路::自己型の経路;
use crate::型の分量::実装の行::実装Kind;
use crate::型の分量::{ファイルの観測, 宣言の分量, 観測, 集計する};

fn 定義(型名: &str, 分量: 宣言の分量) -> 観測 {
    let 型名 = 型名.to_string();
    観測::型定義 { 型名, 分量 }
}

fn 実装(経路の文字列: &str, メソッド数: usize) -> 観測 {
    観測::実装ブロック {
        自己型の経路: 自己型の経路::from文字列(経路の文字列),
        種類: 実装Kind::固有,
        メソッド数,
    }
}

fn ファイル(パス: &str, 観測list: Vec<観測>) -> ファイルの観測 {
    ファイルの観測 {
        パス: PathBuf::from(パス),
        観測list,
        取り込みの索引: 取り込みの索引::fromファイルの内容(""),
    }
}

#[test]
fn 複数のファイルに散らばったimplのファイル数とメソッド数を型ごとに合算し分散ファイル数の多い順に並べる() {
    let 観測 = vec![
        ファイル("src/a.rs", vec![定義("大", 宣言の分量::構造体のフィールド数(3)), 実装("大", 2)]),
        ファイル("src/b.rs", vec![実装("大", 1), 定義("小", 宣言の分量::列挙の選択肢数(1))]),
    ];
    let 型ごとの計測list = 集計する(&観測).型ごとの計測list;
    assert_eq!(型ごとの計測list[0].所在.to_string(), "src/a.rs::大");
    assert_eq!(型ごとの計測list[0].実装ファイルlist.len(), 2);
    assert_eq!(型ごとの計測list[0].メソッド総数, 3);
    assert_eq!(型ごとの計測list[1].所在.to_string(), "src/b.rs::小");
    assert_eq!(型ごとの計測list[1].宣言.最も大きい宣言().unwrap().指標名(), "選択肢数");
}

#[test]
fn 同じ名前の型が別のファイルにあるとき別々の型として数える() {
    let 観測 = vec![
        ファイル("crates/blitz_app/src/cli/types.rs", vec![定義("起動設定", 宣言の分量::構造体のフィールド数(40))]),
        ファイル("xtask/src/smoke/起動設定def.rs", vec![定義("起動設定", 宣言の分量::構造体のフィールド数(10)), 実装("起動設定", 9)]),
    ];
    let 型ごとの計測list = 集計する(&観測).型ごとの計測list;
    assert_eq!(型ごとの計測list.len(), 2);
    let 所在の文字列list: Vec<String> = 型ごとの計測list.iter().map(|計測| format!("{}:{}", 計測.所在, 計測.宣言の件数())).collect();
    assert!(所在の文字列list.contains(&"crates/blitz_app/src/cli/types.rs::起動設定:40".to_string()));
    assert!(所在の文字列list.contains(&"xtask/src/smoke/起動設定def.rs::起動設定:10".to_string()));
}

/// @purpose @contract `#[cfg]`で切り替わる同名の定義が同じファイルに並ぶ形である。後から現れた定義で上書きすると、
/// 40フィールドの型が3フィールドの型に隠れて閾値の検査をすり抜ける(Issue #68と同じ隠れ方)。
#[test]
fn 同じファイルに同名の定義が2つ並ぶとき大きい側の件数を採り1つの宣言に決められないことを保つ() {
    let 見本list = [
        ("大きい定義が先", vec![定義("設定", 宣言の分量::構造体のフィールド数(40)), 定義("設定", 宣言の分量::構造体のフィールド数(3))]),
        ("大きい定義が後", vec![定義("設定", 宣言の分量::構造体のフィールド数(3)), 定義("設定", 宣言の分量::構造体のフィールド数(40))]),
    ];
    let mut 失敗 = Vec::new();
    for (名前, 観測list) in 見本list {
        let 観測 = vec![ファイル("src/a.rs", 観測list)];
        let 型ごとの計測list = 集計する(&観測).型ごとの計測list;
        let 合う = 型ごとの計測list.len() == 1 && 型ごとの計測list[0].宣言の件数() == 40 && 型ごとの計測list[0].宣言.定義の件数() == 2;
        if !合う {
            失敗.push(名前);
        }
    }
    assert!(失敗.is_empty(), "{失敗:?}");
}
