//! 試験用チャンク世界が目録へ宣言するチャンク一辺を所有する。

pub(crate) fn calcチャンク一辺() -> crate::チャンク一辺 {
    crate::チャンク一辺::try_new(100.0).unwrap_or_else(|誤り| panic!("検査用チャンク一辺が不正だった: {誤り}"))
}
