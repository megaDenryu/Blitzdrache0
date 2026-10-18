//! Escaクレートの試験(Issue #137)。設計オントロジーの構文の法則は `cargo xtask conform` が検査する。

#[path = "tests/一つの区域test準備.rs"]
mod 一つの区域test準備;
#[path = "tests/区域の閉包に留まる歩行tests.rs"]
mod 区域の閉包に留まる歩行tests;
#[path = "tests/単精度のビットの並びdef.rs"]
mod 単精度のビットの並びdef;
#[path = "tests/地点と経路test準備.rs"]
mod 地点と経路test準備;
#[path = "tests/境目の許容幅の近くの歩行tests.rs"]
mod 境目の許容幅の近くの歩行tests;
#[path = "tests/旅の数え上げ.rs"]
mod 旅の数え上げ;
#[path = "tests/旅の数え上げtests.rs"]
mod 旅の数え上げtests;
#[path = "tests/旅の数え上げtest準備.rs"]
mod 旅の数え上げtest準備;
#[path = "tests/経路の開閉と旅行者の歩行tests.rs"]
mod 経路の開閉と旅行者の歩行tests;
#[path = "tests/経路の開閉の出来事と予定tests.rs"]
mod 経路の開閉の出来事と予定tests;
#[path = "tests/経路の開閉の数え上げ.rs"]
mod 経路の開閉の数え上げ;
#[path = "tests/経路の開閉の数え上げtests.rs"]
mod 経路の開閉の数え上げtests;
