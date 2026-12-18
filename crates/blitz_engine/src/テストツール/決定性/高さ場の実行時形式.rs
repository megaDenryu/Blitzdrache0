//! @purpose @contract 高さ場の実行時形式の決定性の回帰テスト。担当するのは、同じ高さ場から同じバイト列が出ることである。

#![allow(clippy::unwrap_used)]

use crate::テストツール::高さ場の問い合わせtest準備::calc検査用の高さ場;
use crate::高さ場::try_高さ場を実行時形式へ格納する;

#[test]
fn 同じ高さ場は同じバイト列になる() {
    let 高さ場 = calc検査用の高さ場();
    let 一回目 = try_高さ場を実行時形式へ格納する(&高さ場).unwrap();
    let 二回目 = try_高さ場を実行時形式へ格納する(&高さ場).unwrap();
    assert_eq!(一回目, 二回目);
}
