//! @explain @purpose @contract @coupled @see ミュシャ風の装飾の核(クレート名は裁定待ちの語)。
//!
//! Google ドライブの最終モック(JavaScript と Canvas)の植物と二重線の輪郭を移したクレートであり、egui を知らない。植物の核・器官の絵・飾りの形は、Canvas の `ctx` の代わりに描く操作の列へ書く。
//! 描く操作の列から egui の図形を作るのは `blitz_art_nouveau_ornament_egui` である。ここを JS と1対1で照らせる形に保ち、Canvas の再現の判断を egui の側の1か所に閉じるためである。
//! 層の向きは、描く操作の列(と幾何・色・補間と乱数)を最下層にし、植物の核・器官の絵・飾りの形がそれを知る。植物の核は具体の器官の絵を知らず、トレイト越しにだけ呼ぶ。
//! 数は f64 で計算する。JS の数(倍精度)と比べたとき、移植の誤りと丸めの差を取り違えないためである。
//! 注意: このクレートが知ってよいのは blitz_design と thiserror だけであり、`xtask/src/conform/依存の白リスト/ledger.rs` の白リストが機械で強制する。ゲームの実行ファイルの側のクレートはこのクレートに依存しない。
//! 参照: `_doc/設計/ミュシャ風の装飾/任務Aの設計.md` の節2と判断1・判断2。

#![forbid(unsafe_code)]

#[path = "器官の絵.rs"]
pub mod 器官の絵;
#[path = "幾何.rs"]
pub mod 幾何;
#[path = "描く操作の列.rs"]
pub mod 描く操作の列;
#[path = "植物.rs"]
pub mod 植物;
#[path = "測り.rs"]
pub mod 測り;
#[path = "色.rs"]
pub mod 色;
#[path = "補間と乱数.rs"]
pub mod 補間と乱数;
#[path = "飾りの形.rs"]
pub mod 飾りの形;
