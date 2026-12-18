//! @explain @contract @see @purpose ミュシャ風の装飾を egui の図形へ変えるクレート(クレート名は裁定待ちの語)。
//!
//! 装飾の核(`blitz_art_nouveau_ornament`)の描く操作の列から、曲線の分割・塗りの三角形分割・グラデーション・縁のなめらかさ・切り抜きを済ませた egui の図形を作る。植物の絵の控えと飾りの図形の控えもこのクレートが持つ。
//! Canvas の描き方を egui でどう再現するかの判断は、このクレートの1か所に閉じる。核は egui を知らず、JS と1対1で照らせる形に保つためである。
//! 注意: このクレートが知ってよいのは blitz_art_nouveau_ornament・blitz_design・egui だけであり、`xtask/src/conform/依存の白リスト/ledger.rs` の白リストが機械で強制する。ゲームの実行ファイルの側のクレートはこのクレートに依存しない。
//! 参照: `_doc/設計/ミュシャ風の装飾/任務Aの設計.md` の節2と判断1・判断5・判断8。

#![forbid(unsafe_code)]

#[path = "植物の絵の控え.rs"]
pub mod 植物の絵の控え;
#[path = "置いた図形の控えdef.rs"]
mod 置いた図形の控えdef;
#[path = "装飾の図形.rs"]
pub mod 装飾の図形;
#[path = "飾りの図形の控え.rs"]
pub mod 飾りの図形の控え;
