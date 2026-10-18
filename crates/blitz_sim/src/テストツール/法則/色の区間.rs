//! 彩色の法則: 色の区間は全拘束を覆い、同じ色の中の拘束は粒子を共有せず、並べ替えは拘束の集合を変えない。
//! 参照: `_doc/設計/エンジンのAPI/blitz_simのAPI_XPBDと布.md`「6.2 グラフ彩色と隣接表」

use std::collections::BTreeSet;

use blitz_math::{メートル, 逆キログラム};

use crate::拘束グラフ::{グラフ彩色, 不規則グラフの生成条件, 拘束グラフ, 曲げ拘束のバッチ, 曲げ拘束の彩色, 添字付き曲げ拘束, 点添字, 規則格子の生成条件, 拘束グラフの生成Error};
use crate::{コンプライアンス, 布の彩色済み拘束, 布の物性, 布の生成条件, 布データ, 曲げのコンプライアンス, 曲げ拘束の引数, 静止角};

fn 彩色済みの布(一辺粒子数: u32) -> 布の彩色済み拘束 {
    let 布 = 布データ::try_from布の生成条件(&布の生成条件::try_new(一辺粒子数, 0.05, 4.0, [0.0, 1.0, 0.0]).unwrap_or_else(|誤り| panic!("{誤り}"))).unwrap_or_else(|誤り| panic!("{誤り}"));
    布の彩色済み拘束::try_new(&布, &布の物性::硬い()).unwrap_or_else(|誤り| panic!("{誤り}"))
}

fn 色の中で点が重ならない(彩色: &グラフ彩色) {
    let 拘束一覧 = 彩色.並べ替えたグラフ().拘束一覧();
    for 区間 in 彩色.色の区間一覧() {
        let 開始 = 区間.開始.配列添字();
        let 本数 = usize::try_from(区間.本数).unwrap_or_else(|誤り| panic!("{誤り}"));
        let mut 触った点 = BTreeSet::new();
        for 拘束 in &拘束一覧[開始..開始 + 本数] {
            assert!(触った点.insert(拘束.a), "色の中で点{:?}が重なった", 拘束.a);
            assert!(触った点.insert(拘束.b), "色の中で点{:?}が重なった", 拘束.b);
        }
    }
}

fn 並べ替えは元の拘束の置換である(元: &拘束グラフ, 彩色: &グラフ彩色) {
    let 元の集合: BTreeSet<(u32, u32)> = 元.拘束一覧().iter().map(|拘束| (拘束.a.値(), 拘束.b.値())).collect();
    let 並べ替えの集合: BTreeSet<(u32, u32)> = 彩色.並べ替えたグラフ().拘束一覧().iter().map(|拘束| (拘束.a.値(), 拘束.b.値())).collect();
    assert_eq!(元の集合, 並べ替えの集合);
    assert_eq!(元.拘束の数(), 彩色.並べ替えたグラフ().拘束の数());
    let 区間の合計: u32 = 彩色.色の区間一覧().iter().map(|区間| 区間.本数).sum();
    assert_eq!(usize::try_from(区間の合計).unwrap_or_else(|誤り| panic!("{誤り}")), 元.拘束の数());
}

#[test]
fn 布の距離拘束の色の区間は全拘束を覆い同じ色の中で粒子を共有しない() {
    let 拘束 = 彩色済みの布(8);
    let 一覧 = 拘束.拘束グラフ().拘束一覧();
    let 合計: u32 = 拘束.色の区間一覧().iter().map(|区間| 区間.本数).sum();
    assert_eq!(usize::try_from(合計).unwrap_or_else(|誤り| panic!("{誤り}")), 拘束.拘束の数());
    for 区間 in 拘束.色の区間一覧() {
        let 開始 = 区間.開始.配列添字();
        let mut 触った点 = BTreeSet::new();
        for 拘束 in &一覧[開始..開始 + usize::try_from(区間.本数).unwrap_or_else(|誤り| panic!("{誤り}"))] {
            assert!(触った点.insert(拘束.a) && 触った点.insert(拘束.b));
        }
    }
}

#[test]
fn 布の曲げ拘束の色の区間は全拘束を覆い同じ色の中で粒子を共有しない() {
    let 彩色 = 彩色済みの布(8);
    let 彩色 = 彩色.曲げ拘束の彩色();
    let 合計: u32 = 彩色.色の区間一覧().iter().map(|区間| 区間.本数).sum();
    assert_eq!(usize::try_from(合計).unwrap_or_else(|誤り| panic!("{誤り}")), 彩色.拘束の数());
    for 区間 in 彩色.色の区間一覧() {
        let 開始 = 区間.開始.配列添字();
        let mut 触った点 = BTreeSet::new();
        for 拘束 in &彩色.拘束一覧()[開始..開始 + usize::try_from(区間.本数).unwrap_or_else(|誤り| panic!("{誤り}"))] {
            assert!(拘束.点一覧().iter().all(|点| 触った点.insert(*点)));
        }
    }
}

#[test]
fn 規則格子と不規則グラフの彩色は点を共有せず元の拘束の置換である() {
    let 格子 = 拘束グラフ::try_from規則格子の生成条件(&規則格子の生成条件 {
        点の数: 16 * 16,
        粒子間隔: メートル::new(0.05),
        一点の逆質量: 逆キログラム::try_new(100.0).unwrap_or_else(|誤り| panic!("{誤り}")),
        コンプライアンス: コンプライアンス::try_new(0.005).unwrap_or_else(|誤り| panic!("{誤り}")),
    })
    .unwrap_or_else(|誤り| panic!("{誤り}"));
    let 格子の彩色 = グラフ彩色::new(&格子);
    色の中で点が重ならない(&格子の彩色);
    並べ替えは元の拘束の置換である(&格子, &格子の彩色);

    let 不規則 = 拘束グラフ::try_from不規則グラフの生成条件(&不規則グラフの生成条件 {
        点の数: 256,
        種: 7,
        立方体の一辺: メートル::new(2.0),
        一点の逆質量: 逆キログラム::try_new(100.0).unwrap_or_else(|誤り| panic!("{誤り}")),
        コンプライアンス: コンプライアンス::try_new(0.005).unwrap_or_else(|誤り| panic!("{誤り}")),
    })
    .unwrap_or_else(|誤り| panic!("{誤り}"));
    let 不規則の彩色 = グラフ彩色::new(&不規則);
    色の中で点が重ならない(&不規則の彩色);
    並べ替えは元の拘束の置換である(&不規則, &不規則の彩色);
}

fn 曲げ拘束(a: u32, b: u32, c: u32, d: u32) -> Result<添字付き曲げ拘束, 拘束グラフの生成Error> {
    添字付き曲げ拘束::try_new(点添字::new(a), 点添字::new(b), 点添字::new(c), 点添字::new(d), 曲げ拘束の引数::new(静止角::零(), 曲げのコンプライアンス::硬い()))
}

/// 4点を触る拘束は、辺を1本しか共有しない隣どうしでも同じ色になれない。
#[test]
fn 曲げ拘束のバッチの色の区間は全拘束を覆い同じ色の中で点を共有しない() {
    let 一覧: Vec<_> = [(0, 1, 2, 3), (1, 2, 0, 4), (5, 6, 7, 8), (3, 4, 1, 9)]
        .iter()
        .map(|&(a, b, c, d)| 曲げ拘束(a, b, c, d).unwrap_or_else(|誤り| panic!("{誤り}")))
        .collect();
    let 彩色 = 曲げ拘束の彩色::new(&曲げ拘束のバッチ::try_new(10, 一覧).unwrap_or_else(|誤り| panic!("{誤り}")));
    let 合計: u32 = 彩色.色の区間一覧().iter().map(|区間| 区間.本数).sum();
    assert_eq!(usize::try_from(合計).unwrap_or_else(|誤り| panic!("{誤り}")), 彩色.拘束の数());
    for 区間 in 彩色.色の区間一覧() {
        let 開始 = 区間.開始.配列添字();
        let mut 触った点 = BTreeSet::new();
        for 拘束 in &彩色.拘束一覧()[開始..開始 + usize::try_from(区間.本数).unwrap_or_else(|誤り| panic!("{誤り}"))] {
            assert!(拘束.点一覧().iter().all(|点| 触った点.insert(*点)));
        }
    }
}
