//! blitz_assemblyの回帰テストの置き場。

#[path = "テストツール/仕様.rs"]
mod 仕様;
#[path = "テストツール/往復.rs"]
mod 往復;
#[path = "テストツール/決定性.rs"]
mod 決定性;
#[path = "テストツール/法則.rs"]
mod 法則;

#[path = "テストツール/接合test準備.rs"]
pub(crate) mod 接合test準備;

#[path = "テストツール/ベイ格子test準備.rs"]
pub(crate) mod ベイ格子test準備;
#[path = "テストツール/ベイ格子と規則の突き合わせtest準備.rs"]
pub(crate) mod ベイ格子と規則の突き合わせtest準備;
#[path = "テストツール/一間四方の骨格test準備.rs"]
pub(crate) mod 一間四方の骨格test準備;
#[path = "テストツール/一間四方の骨格の接合点test準備.rs"]
pub(crate) mod 一間四方の骨格の接合点test準備;
#[path = "テストツール/一間四方の骨格の規則test準備.rs"]
pub(crate) mod 一間四方の骨格の規則test準備;
#[path = "テストツール/一間四方の骨格へ取り付く部品の接合点test準備.rs"]
pub(crate) mod 一間四方の骨格へ取り付く部品の接合点test準備;
#[path = "テストツール/出窓つきの家の展開test準備.rs"]
pub(crate) mod 出窓つきの家の展開test準備;
#[path = "テストツール/壁の外面の飾りtest準備.rs"]
pub(crate) mod 壁の外面の飾りtest準備;
#[path = "テストツール/壁面test準備.rs"]
pub(crate) mod 壁面test準備;
#[path = "テストツール/家並みの集約test準備.rs"]
pub(crate) mod 家並みの集約test準備;
#[path = "テストツール/展開test準備.rs"]
pub(crate) mod 展開test準備;
#[path = "テストツール/木の規則test準備.rs"]
pub(crate) mod 木の規則test準備;
#[path = "テストツール/煙突の接合点test準備.rs"]
pub(crate) mod 煙突の接合点test準備;
#[path = "テストツール/部品の境界箱test準備.rs"]
pub(crate) mod 部品の境界箱test準備;

#[path = "テストツール/ベイ格子の手順test準備.rs"]
pub(crate) mod ベイ格子の手順test準備;
#[path = "テストツール/壁へ差し込む配置test準備.rs"]
pub(crate) mod 壁へ差し込む配置test準備;
#[path = "テストツール/木の接合の配置test準備.rs"]
pub(crate) mod 木の接合の配置test準備;
#[path = "テストツール/根と床と積層の配置test準備.rs"]
pub(crate) mod 根と床と積層の配置test準備;
