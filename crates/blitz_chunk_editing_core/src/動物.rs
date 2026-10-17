//! 動物: ゲーム世界に置く生き物の配置情報の種類。動物定義の表(キツネ1件)・動物の配置・借りた動物の配置情報・世界の動物・動物のコマンドと取り消しの材料・動物の `配置情報置き場` の実装を持つ。
//! 世界のファイルは、世界に置いた動物の並びを `世界の動物` で1つ持ち、保存の形の区画の種類8へ書く。チャンクごとに分けない。
//! エディターは動物の見た目のモデルを読まず、外接箱の箱で描く。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「配置情報の約束」の「動物」。

#[path = "動物/世界の動物def.rs"]
mod 世界の動物def;
#[path = "動物/動物のコマンドdef.rs"]
mod 動物のコマンドdef;
#[path = "動物/動物の取り消しの材料def.rs"]
mod 動物の取り消しの材料def;
#[path = "動物/動物の外接箱def.rs"]
mod 動物の外接箱def;
#[path = "動物/動物の確認errordef.rs"]
mod 動物の確認errordef;
#[path = "動物/動物の識別子def.rs"]
mod 動物の識別子def;
#[path = "動物/動物の配置def.rs"]
mod 動物の配置def;
#[path = "動物/動物の配置情報def.rs"]
mod 動物の配置情報def;
#[path = "動物/動物の配置情報置き場def.rs"]
mod 動物の配置情報置き場def;
#[path = "動物/動物定義def.rs"]
mod 動物定義def;
#[path = "動物/動物定義の識別子def.rs"]
mod 動物定義の識別子def;
#[path = "動物/確かめた動物のコマンドdef.rs"]
mod 確かめた動物のコマンドdef;
#[path = "動物/置ける動物定義の表.rs"]
mod 置ける動物定義の表;
#[path = "動物/見た目のモデルの名前def.rs"]
mod 見た目のモデルの名前def;

#[cfg(test)]
#[path = "動物/動物tests.rs"]
mod 動物tests;
#[cfg(test)]
#[path = "動物/動物test準備.rs"]
mod 動物test準備;

pub use 世界の動物def::世界の動物;
pub use 動物のコマンドdef::動物Command;
pub use 動物の取り消しの材料def::動物の取り消しの材料;
pub use 動物の外接箱def::動物の外接箱;
pub use 動物の確認errordef::動物の確認Error;
pub use 動物の識別子def::動物の識別子;
pub use 動物の配置def::動物の配置;
pub use 動物の配置情報def::動物の配置情報;
pub use 動物の配置情報置き場def::動物の配置情報置き場;
pub use 動物定義def::動物定義;
pub use 動物定義の識別子def::動物定義の識別子;
pub use 確かめた動物のコマンドdef::確かめた動物のコマンド;
pub use 見た目のモデルの名前def::見た目のモデルの名前;
