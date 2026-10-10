//! GPUバイト列化の単体テスト(判断55): 件数×固定長とバイト列長が一致すること。

#![allow(clippy::unwrap_used)]

use crate::cloth::{布の生成条件, try_from布の生成条件, 布データ};

use super::particle_bytes::粒子バイト列にする;

fn 試験用布() -> 布データ {
    let 仕様 = 布の生成条件::try_new(4, 1.0, 10.0, [0.0, 0.0, 0.0]).unwrap();
    try_from布の生成条件(&仕様).unwrap()
}

#[test]
fn 粒子バイト列長は件数times32になる() {
    let 布 = 試験用布();
    assert_eq!(粒子バイト列にする(&布).len(), 布.粒子一覧.len() * 32);
}
