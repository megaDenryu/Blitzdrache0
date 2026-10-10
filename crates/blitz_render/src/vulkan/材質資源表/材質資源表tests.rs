//! 資源表世代の状態遷移を固定する狭い検査。担当するのは、GPUの実物に依らない検査用の供給元と材質の組み立てを用意し、
//! 世代・台帳・梱包工程の検査へ配ることである。
//!
//! 参照: `_doc/設計/GPU資源束縛の分離と索引化.md`「段階導入」の段4aが挙げる(i)から(vi)がこの木の検査の一覧である。

#[path = "材質資源表tests/fallback_tests.rs"]
mod fallback_tests;
#[path = "材質資源表tests/フレームの結末tests.rs"]
mod フレームの結末tests;
#[path = "材質資源表tests/フレーム保持状況tests.rs"]
mod フレーム保持状況tests;
#[path = "材質資源表tests/世代tests.rs"]
mod 世代tests;
#[path = "材質資源表tests/供給元test準備.rs"]
mod 供給元test準備;
#[path = "材質資源表tests/公開tests.rs"]
mod 公開tests;
#[path = "材質資源表tests/再読み込みtests.rs"]
mod 再読み込みtests;
#[path = "材質資源表tests/台帳tests.rs"]
mod 台帳tests;
#[path = "材質資源表tests/容量tests.rs"]
mod 容量tests;
#[path = "材質資源表tests/書き換える重みtests.rs"]
mod 書き換える重みtests;
#[path = "材質資源表tests/材質test準備.rs"]
mod 材質test準備;
#[path = "材質資源表tests/梱包tests.rs"]
mod 梱包tests;
#[path = "材質資源表tests/構築の失敗tests.rs"]
mod 構築の失敗tests;
#[path = "材質資源表tests/登録tests.rs"]
mod 登録tests;
#[path = "材質資源表tests/登録簿tests.rs"]
mod 登録簿tests;
