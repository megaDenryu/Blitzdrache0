//! @see 参照: `_doc/設計/エンジンのAPI/blitz_renderのAPI.md`「4. スキン・布・粒子」

#![allow(clippy::unwrap_used)]

use crate::布の刻み幅;
use blitz_math::秒;

struct 布の刻み幅の見本 {
    名前: &'static str,
    値: f32,
    受理するか: bool,
}

#[rustfmt::skip]
fn 布の刻み幅の見本一覧() -> [布の刻み幅の見本; 4] {
    [
        布の刻み幅の見本 { 名前: "正の刻み", 値: 0.5, 受理するか: true },
        布の刻み幅の見本 { 名前: "零", 値: 0.0, 受理するか: false },
        布の刻み幅の見本 { 名前: "負", 値: -1.0, 受理するか: false },
        布の刻み幅の見本 { 名前: "非数", 値: f32::NAN, 受理するか: false },
    ]
}

#[test]
fn 布の刻み幅は0以下と非有限の秒を拒む() {
    let mut 失敗一覧 = Vec::new();
    for 見本 in 布の刻み幅の見本一覧() {
        if (布の刻み幅::try_new(秒::new(1.0) * 見本.値).is_ok_and(|刻み| 刻み.秒().値() == 見本.値)) != 見本.受理するか {
            失敗一覧.push(format!("見本「{}」: 結果が期待と違う", 見本.名前));
        }
    }
    assert!(失敗一覧.is_empty(), "{}", 失敗一覧.join("\n"));
}
