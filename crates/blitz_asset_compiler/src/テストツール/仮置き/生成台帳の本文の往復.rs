//! 生成台帳の本文の往復の回帰テスト。台帳のテキストが組み立てと解析で同じ中身に戻り、形式宣言が違うテキストは拒まれる。

#![allow(clippy::unwrap_used)]

use std::collections::BTreeMap;

use blitz_engine::チャンク座標;

use crate::生成台帳def::生成台帳の本文def::生成台帳の本文;
use crate::生成台帳def::{マップ生成の乱数の種, 内容ハッシュ, 生成台帳の見出し, 種の由来};

#[test]
fn 台帳のテキストが往復する() {
    let 見出し = 生成台帳の見出し::fromテスト用の版7の見本の種の由来(種の由来::種から焼いた(マップ生成の乱数の種::new(20260810)));
    let mut ハッシュmap = BTreeMap::new();
    ハッシュmap.insert(チャンク座標::new(-1, 2), 内容ハッシュ::fromバイト列("手前".as_bytes()));
    ハッシュmap.insert(チャンク座標::new(3, -4), 内容ハッシュ::fromバイト列("隣".as_bytes()));
    let 中身 = 生成台帳の本文::組み立てる(見出し, &ハッシュmap).try_解析する().unwrap();
    assert_eq!(中身.見出し, 見出し);
    assert_eq!(中身.チャンクごとの内容ハッシュ, ハッシュmap);
}

#[test]
fn 種を持たない見出しも往復する() {
    let 見出し = 生成台帳の見出し::fromテスト用の版7の見本の種の由来(種の由来::種を持たない);
    let 本文 = 生成台帳の本文::組み立てる(見出し, &BTreeMap::new());
    assert_eq!(本文.try_解析する().unwrap().見出し, 見出し);
}

#[test]
fn 形式宣言が違うテキストを拒む() {
    let 別形式の本文 = 生成台帳の本文::from読み取った文字列("blitz_chunk_directory 1\nseed none\n".to_string());
    assert!(別形式の本文.try_解析する().is_err());
}
