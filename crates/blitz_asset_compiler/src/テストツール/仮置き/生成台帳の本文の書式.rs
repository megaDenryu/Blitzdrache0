//! @explain @contract @purpose 生成台帳の本文の書式の契約の回帰テスト。組み立てた文字列を固定の期待値と1文字ずつ突き合わせる。
//!
//! 組み立てと解析の自己往復では、書式と解析を同時に変えた退行を検出できない。台帳は決定性の突き合わせから
//! 除いてあるため、書式の不変を守るのはこの検査だけである。見出しの2つの内容ハッシュは既知のバイト列から
//! 求めた値であり、実行ファイルの中身にも実行の環境にも依らない。

#![allow(clippy::unwrap_used)]

use std::collections::BTreeMap;

use blitz_engine::チャンク座標;

use crate::生成台帳def::生成台帳の本文def::生成台帳の本文;
use crate::生成台帳def::生成器のバージョンdef::生成器のバージョン;
use crate::生成台帳def::{マップ生成の乱数の種, 内容ハッシュ, 生成台帳の見出し, 種の由来};

/// @contract @explain 挿入の順を東の順でも南の順でもない順序にして、文字列の順序が挿入の順でなく座標の順で決まることを確認する。
/// 期待する順序は東(x)を先、南(z)を後に見る辞書式である。
const 挿入する順の座標一覧: [(i32, i32); 4] = [(1, -1), (-1, 2), (1, -2), (-1, -1)];

const 期待する台帳の文字列: &str = "blitz_generation_ledger 1\n\
seed 20260810\n\
generator_version 7\n\
generator_image dd041024dfeb38eb\n\
bake_options 4fb560225adbe2fe\n\
chunk -1 -1 4476609c79f9b72b\n\
chunk -1 2 4476609c79f9b72b\n\
chunk 1 -2 4476609c79f9b72b\n\
chunk 1 -1 4476609c79f9b72b\n";

#[test]
fn 台帳の文字列が固定の書式と一致する() {
    let 見出し = 生成台帳の見出し::from読み取った値(
        種の由来::種から焼いた(マップ生成の乱数の種::new(20260810)),
        生成器のバージョン::new(7),
        内容ハッシュ::fromバイト列(b"generator image"),
        内容ハッシュ::fromバイト列(b"bake options"),
    );
    let mut 記録 = BTreeMap::new();
    for (東, 南) in 挿入する順の座標一覧 {
        記録.insert(チャンク座標::new(東, 南), 内容ハッシュ::fromバイト列(b"chunk source"));
    }
    assert_eq!(生成台帳の本文::組み立てる(見出し, &記録).文字列(), 期待する台帳の文字列);
}

/// @contract @purpose 種を持たない台帳の文字列も固定する。欄を空にせず`none`と書くのは、種の欄が消えると行の位置が動くためである。
#[test]
fn 種を持たない台帳の文字列が固定の書式と一致する() {
    let 見出し = 生成台帳の見出し::from読み取った値(種の由来::種を持たない, 生成器のバージョン::new(1), 内容ハッシュ::fromバイト列(b"generator image"), 内容ハッシュ::fromバイト列(b"bake options"));
    let 本文 = 生成台帳の本文::組み立てる(見出し, &BTreeMap::new());
    assert_eq!(本文.文字列(), "blitz_generation_ledger 1\nseed none\ngenerator_version 1\ngenerator_image dd041024dfeb38eb\nbake_options 4fb560225adbe2fe\n");
}

/// @contract @purpose 固定した文字列が今の解析でそのまま読めることも確認する。書式だけを変えて解析を直し忘れる退行を止める。
#[test]
fn 固定の書式の文字列を今の解析処理で読める() {
    let 中身 = 生成台帳の本文::from読み取った文字列(期待する台帳の文字列.to_string()).try_解析する().unwrap();
    assert_eq!(中身.チャンクごとの内容ハッシュ.len(), 挿入する順の座標一覧.len());
    assert!(中身.チャンクごとの内容ハッシュ.contains_key(&チャンク座標::new(1, -2)));
}
