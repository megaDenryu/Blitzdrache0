//! 構成と、その構成が作った時刻と照明の対応を確かめる番号。番号は描画の値の計算へ渡さない。
//! 判定の発行元と取り違えないため、構成の発行元は別の型にする。

use std::sync::atomic::{AtomicU64, Ordering};

static 次に払い出す構成の発行元の番号: AtomicU64 = AtomicU64::new(0);

// この不変の番号は、構成と時刻と照明が同じ発行元かを値の等しさで判断するために持つ。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct 天空の見え方の構成の発行元(u64);

impl 天空の見え方の構成の発行元 {
    pub(super) fn 払い出す() -> Self {
        // 一意性だけが必要であり、描画の状態を原子操作で共有するものではない。
        let 番号 = 次に払い出す構成の発行元の番号
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |番号| 番号.checked_add(1))
            .unwrap_or_else(|_| panic!("天空の見え方の構成の発行元は重複しないという不変条件を保てない: u64の番号を使い切った"));
        Self(番号)
    }
}
