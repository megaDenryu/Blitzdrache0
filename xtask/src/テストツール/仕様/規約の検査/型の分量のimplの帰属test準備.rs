//! @explain implの帰属の仕様のテストが共有する、実装ブロック1件を本番の集計(`集計する`)へ通して帰属先を確かめる補助。

use std::path::{Path, PathBuf};

use crate::型の分量::取り込みの索引def::取り込みの索引;
use crate::型の分量::型の経路::自己型の経路;
use crate::型の分量::実装の行::実装Kind;
use crate::型の分量::{ファイルの観測, 宣言の分量, 観測, 走査範囲の型計測, 集計する};

pub(super) enum 期待する引き当て {
    所在が決まる(&'static str),
    候補を1つに絞れない(Option<&'static str>),
}

pub(super) struct 実装の見本 {
    pub(super) 名前: &'static str,
    pub(super) 定義のファイル一覧: &'static [&'static str],
    pub(super) 実装ブロックのファイル: &'static str,
    pub(super) 種類: 実装Kind,
    pub(super) 経路: &'static str,
    pub(super) 取り込み: &'static str,
    pub(super) 期待: 期待する引き当て,
}

pub(super) const 近い定義と遠い定義: &[&str] = &["a/src/near/def.rs", "a/src/far/def.rs"];

fn 設定の定義の観測() -> 観測 {
    観測::型定義 {
        型名: "設定".to_string(),
        分量: 宣言の分量::構造体のフィールド数(1),
    }
}

fn 実装ブロック1件を集計する(見本: &実装の見本) -> 走査範囲の型計測 {
    let 取り込みを読む = |パス: &str| 取り込みの索引::fromファイルの内容(if パス == 見本.実装ブロックのファイル { 見本.取り込み } else { "" });
    let mut ファイル一覧: Vec<ファイルの観測> = 見本
        .定義のファイル一覧
        .iter()
        .map(|パス| ファイルの観測 {
            パス: PathBuf::from(パス),
            観測list: vec![設定の定義の観測()],
            取り込みの索引: 取り込みを読む(パス),
        })
        .collect();
    let 実装 = 観測::実装ブロック {
        自己型の経路: 自己型の経路::from文字列(見本.経路),
        種類: 見本.種類,
        メソッド数: 1,
    };
    match ファイル一覧.iter_mut().find(|ファイル| ファイル.パス == Path::new(見本.実装ブロックのファイル)) {
        Some(ファイル) => ファイル.観測list.push(実装),
        None => ファイル一覧.push(ファイルの観測 {
            パス: PathBuf::from(見本.実装ブロックのファイル),
            観測list: vec![実装],
            取り込みの索引: 取り込みを読む(見本.実装ブロックのファイル),
        }),
    }
    集計する(&ファイル一覧)
}

fn 実装ブロックの帰属先一覧(計測: &走査範囲の型計測, 実装ブロックのファイル: &str) -> Vec<String> {
    計測.型ごとの計測list.iter().filter(|型| 型.実装ファイルlist.contains(Path::new(実装ブロックのファイル))).map(|型| 型.所在.to_string()).collect()
}

pub(super) fn 見本を確かめる(見本: &実装の見本) {
    let 計測 = 実装ブロック1件を集計する(見本);
    let 帰属先一覧 = 実装ブロックの帰属先一覧(&計測, 見本.実装ブロックのファイル);
    match 見本.期待 {
        期待する引き当て::所在が決まる(所在) => {
            assert_eq!(帰属先一覧, vec![所在.to_string()], "{}", 見本.名前);
            assert!(計測.定義の候補を1つに絞れなかった実装ブロックlist.is_empty(), "{}: 絞れなかった実装ブロックが残っている", 見本.名前);
        }
        期待する引き当て::候補を1つに絞れない(候補) => {
            assert!(帰属先一覧.is_empty(), "{}: 1つへ絞ってはならない", 見本.名前);
            assert_eq!(計測.定義の候補を1つに絞れなかった実装ブロックlist.len(), 1, "{}: 引き当てられなかった実装ブロックとして1件返す", 見本.名前);
            if let Some(候補) = 候補 {
                assert_eq!(計測.定義の候補を1つに絞れなかった実装ブロックlist[0].候補の文字列(), 候補, "{}", 見本.名前);
            }
        }
    }
}
