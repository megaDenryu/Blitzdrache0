//! @purpose @contract 高さ場の実行時形式の契約の回帰テスト。担当するのは、高さ場のヘッダーが種別4の版1であることである。

#![allow(clippy::unwrap_used)]

use crate::テストツール::高さ場の問い合わせtest準備::calc検査用の高さ場;
use crate::高さ場::try_高さ場を実行時形式へ格納する;
use crate::{try_実行時アセットを開く, アセット形式のバージョン, 実行時アセットKind};

#[test]
fn 高さ場のヘッダーは種別4の版1である() {
    let バイト列 = try_高さ場を実行時形式へ格納する(&calc検査用の高さ場()).unwrap();
    let アセット = try_実行時アセットを開く(&バイト列).unwrap();
    assert_eq!(アセット.種別, 実行時アセットKind::高さ場);
    assert_eq!(アセット.種別.番号(), 4);
    assert_eq!(アセット.形式版, アセット形式のバージョン::V1);
}
