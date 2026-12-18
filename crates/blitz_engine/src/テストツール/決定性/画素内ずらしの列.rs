//! @purpose @contract 画素内ずらしの列の決定性の回帰テスト。担当するのは、同じ添字から同じ値が出ることである。

use crate::テストツール::画素内ずらしの列test準備::calc列;

#[test]
fn 同じ添字からは同じ値が出る() {
    assert_eq!(calc列(), calc列());
}
