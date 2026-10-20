//! blitz_assemblyの仕様の回帰テスト。テストの関数は、説明書 `_doc/設計/エンジンのAPI/blitz_assemblyのAPI.md` の仕様の1文を名前にし、`参照:` で節を指す。

#[path = "仕様/拒まれる見本test準備.rs"]
mod 拒まれる見本test準備;
#[path = "仕様/部品カタログtest準備.rs"]
mod 部品カタログtest準備;

#[path = "仕様/ベイ格子の値.rs"]
mod ベイ格子の値;
#[path = "仕様/ベイ格子の手順.rs"]
mod ベイ格子の手順;
#[path = "仕様/ベイ格子の組み手.rs"]
mod ベイ格子の組み手;
#[path = "仕様/家の階.rs"]
mod 家の階;
#[path = "仕様/展開の棄却.rs"]
mod 展開の棄却;
#[path = "仕様/展開の正解表.rs"]
mod 展開の正解表;
#[path = "仕様/接合の棄却.rs"]
mod 接合の棄却;
#[path = "仕様/接合点の語彙.rs"]
mod 接合点の語彙;
#[path = "仕様/接合種別の対応.rs"]
mod 接合種別の対応;
#[path = "仕様/空の候補の拒否.rs"]
mod 空の候補の拒否;
#[path = "仕様/部品カタログ.rs"]
mod 部品カタログ;
