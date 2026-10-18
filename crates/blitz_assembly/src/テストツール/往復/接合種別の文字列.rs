//! 接合種別と文字列表記の往復の回帰テスト。担当するのは、全接合種別の文字列表記が元の種別へ読み戻せることである。

#![allow(clippy::unwrap_used)]

use crate::{全接合種別, 接合種別};

#[test]
fn 文字列は種別と往復する() {
    for 種別 in 全接合種別 {
        assert_eq!(接合種別::try_from文字列(種別.文字列()).unwrap(), 種別);
    }
}
