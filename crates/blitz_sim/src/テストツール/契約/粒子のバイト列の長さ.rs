//! @contract 粒子のGPUバイト列の長さの契約の回帰テスト。担当するのは、バイト列の長さが件数と固定長の積に一致することである(判断55)。

#![allow(clippy::unwrap_used)]

use blitz_math::{キログラム, メートル, 位置};

use crate::{布の生成条件, 布データ};

fn テスト用布() -> 布データ {
    let 生成条件 = 布の生成条件::try_new(
        4,
        メートル::new(1.0),
        キログラム::try_new(10.0).unwrap_or_else(|エラー| panic!("{エラー}")),
        位置::new(メートル::new(0.0), メートル::new(0.0), メートル::new(0.0)),
    )
    .unwrap();
    布データ::try_from布の生成条件(&生成条件).unwrap()
}

#[test]
fn 粒子バイト列長は件数times32になる() {
    let 布 = テスト用布();
    assert_eq!(布.to粒子のバイト列().len(), 布.粒子一覧().len() * 32);
}
