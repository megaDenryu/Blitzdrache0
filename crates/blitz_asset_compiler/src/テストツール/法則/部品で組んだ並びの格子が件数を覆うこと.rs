//! 部品で組んだ並びの件数が決める格子の列数と行数の法則の回帰テスト。担当するのは、格子の升目の数が件数以上であることである。

#![allow(clippy::unwrap_used)]

use crate::部品で組んだ並びの件数;

#[test]
fn 格子は件数を覆う() {
    let mut 失敗一覧 = Vec::new();
    for 件数 in [1_usize, 2, 9, 10, 99, 100] {
        let 値 = 部品で組んだ並びの件数::try_new(件数).unwrap();
        let 収まる数 = u32::from(値.格子の列数()) * u32::from(値.格子の行数());
        if 収まる数 < u32::try_from(件数).unwrap() {
            失敗一覧.push(format!("見本「{件数}件」: 格子の升目 {収まる数} 個へ収まらない"));
        }
    }
    assert!(失敗一覧.is_empty(), "{}", 失敗一覧.join("\n"));
}
