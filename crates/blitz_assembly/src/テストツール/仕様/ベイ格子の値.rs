//! @contract @purpose ベイ格子の値の仕様。煙突の段数は0を生成の時に拒む。外部の格子の宣言から段数0の煙突を黙って作らないためである。

#![cfg(test)]

use crate::{ベイ格子の生成Error, 煙突の段数};

/// @contract @see 煙突の段数0は、生成の時に拒まれる。
/// 参照: `_doc/設計/エンジンのAPI/blitz_assemblyのAPI.md`「6.1 宣言と検査」
#[test]
fn 煙突の段数0は生成の時に拒まれる() {
    assert!(matches!(煙突の段数::try_new(0), Err(ベイ格子の生成Error::煙突の段数が零である)));
}
