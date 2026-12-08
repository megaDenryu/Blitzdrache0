//! 彩色の法則のテストが共有する部品: 彩色済みの布の組み立て・色の区間ごとの拘束の点の取り出し・同じ色の中の点の重なりの検出・規則格子と不規則グラフの見本。布の彩色のテストと一般のグラフの彩色のテストの両方がこれを読む。

use std::collections::BTreeSet;

use blitz_math::{キログラム, メートル, 位置, 逆キログラム};

use crate::拘束グラフ::{不規則グラフの生成条件, 拘束グラフ, 点添字, 色の区間, 規則格子の生成条件};
use crate::{コンプライアンス, 布の彩色済み拘束, 布の物性, 布の生成条件, 布データ};

pub(super) fn 彩色済みの布(一辺粒子数: u32) -> 布の彩色済み拘束 {
    let 布 = 布データ::try_from布の生成条件(
        &布の生成条件::try_new(
            一辺粒子数,
            メートル::new(0.05),
            キログラム::try_new(4.0).unwrap_or_else(|エラー| panic!("{エラー}")),
            位置::new(メートル::new(0.0), メートル::new(1.0), メートル::new(0.0)),
        )
        .unwrap_or_else(|エラー| panic!("{エラー}")),
    )
    .unwrap_or_else(|エラー| panic!("{エラー}"));
    布の彩色済み拘束::try_new(&布, &布の物性::硬い()).unwrap_or_else(|エラー| panic!("{エラー}"))
}

/// 色の区間ごとに、区間の拘束それぞれが触る点の列を返す。
pub(super) fn 色ごとの拘束の点<T>(区間一覧: &[色の区間], 拘束一覧: &[T], 触る点: impl Fn(&T) -> Vec<点添字>) -> Vec<Vec<Vec<点添字>>> {
    区間一覧
        .iter()
        .map(|区間| {
            let 開始 = 区間.開始.配列添字();
            let 本数 = usize::try_from(区間.本数).unwrap_or_else(|エラー| panic!("{エラー}"));
            拘束一覧[開始..開始 + 本数].iter().map(&触る点).collect()
        })
        .collect()
}

/// 同じ色の中で点が重なった箇所の文を返す。
pub(super) fn calc色の中で点が重なった文(名前: &str, 色ごと: &[Vec<Vec<点添字>>]) -> Vec<String> {
    let mut 文一覧 = Vec::new();
    for 色 in 色ごと {
        let mut 触った点 = BTreeSet::new();
        for 点 in 色.iter().flatten() {
            if !触った点.insert(*点) {
                文一覧.push(format!("見本「{名前}」: 色の中で点{点:?}が重なった"));
            }
        }
    }
    文一覧
}

pub(super) fn calc区間の本数の合計(区間一覧: &[色の区間]) -> usize {
    区間一覧.iter().map(|区間| usize::try_from(区間.本数).unwrap_or_else(|エラー| panic!("{エラー}"))).sum()
}

pub(super) fn 元の拘束の集合(グラフ: &拘束グラフ) -> BTreeSet<(u32, u32)> {
    グラフ.拘束一覧().iter().map(|拘束| (拘束.第1の点.値(), 拘束.第2の点.値())).collect()
}

pub(super) struct 彩色の見本 {
    pub(super) 名前: &'static str,
    pub(super) グラフ: 拘束グラフ,
}

pub(super) fn 彩色の見本一覧() -> [彩色の見本; 2] {
    let 逆質量 = 逆キログラム::try_new(100.0).unwrap_or_else(|エラー| panic!("{エラー}"));
    let コンプライアンス = コンプライアンス::try_new(0.005).unwrap_or_else(|エラー| panic!("{エラー}"));
    let 格子 = 拘束グラフ::try_from規則格子の生成条件(&規則格子の生成条件::new(16 * 16, メートル::new(0.05), 逆質量, コンプライアンス)).unwrap_or_else(|エラー| panic!("{エラー}"));
    let 不規則 = 拘束グラフ::try_from不規則グラフの生成条件(&不規則グラフの生成条件::new(256, 7, メートル::new(2.0), 逆質量, コンプライアンス)).unwrap_or_else(|エラー| panic!("{エラー}"));
    [
        彩色の見本 { 名前: "規則格子", グラフ: 格子 },
        彩色の見本 {
            名前: "不規則グラフ", グラフ: 不規則
        },
    ]
}
