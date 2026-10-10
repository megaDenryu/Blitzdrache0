//! アセットの置き場: ソースと実行時形式の置き場を役割ごとに表す型の集まり。置き場の中の名前は、ソースの側を
//! `ソースアセットのパス`、実行時形式の側を `blitz_engine::実行時アセットのパス` のパスの宣言だけが持つ。
//!
//! 役割ごとに型を分けるのは、ソースの置き場と生成物の置き場が同じ絶対ディレクトリパスでは取り違えても型が通るためである。
//! 名前の文字列を型の中にも持たないのは、文字列の写しが2つのバイナリへ散ると、食い違ったときに「ファイルが見つからない」という
//! 遠い場所の失敗になるためである。写しを注意書きで同期させない。
//! 参照: `_doc/設計/パスの宣言.md`、`_doc/設計/大規模世界の生成と遠景.md`

mod chunk_height_grid;
#[cfg(test)]
mod cleanup_tests;
mod error;
mod fox_tour_source_directory;
mod height_grid_file;
mod runtime_output_root;
mod source_root;
mod world_extent;
#[path = "asset_layout/アセットの書き出し先の定義.rs"]
mod アセットの書き出し先の定義;
#[cfg(test)]
#[path = "asset_layout/実行時形式の出力ルートの書き出しの試験.rs"]
mod 実行時形式の出力ルートの書き出しの試験;

pub use chunk_height_grid::{チャンクの高さ格子, チャンクの高さ格子ソース};
pub use error::アセットの配置Error;
pub use fox_tour_source_directory::場所巡りの世界のソースディレクトリ;
pub use height_grid_file::高さ格子のファイル;
pub use runtime_output_root::実行時形式の出力ルート;
pub use source_root::{ソースルート, チャンク目録ソースの置き場};
pub use world_extent::{世界の広がり, 世界の広がりの生成Error};
pub(crate) use アセットの書き出し先の定義::アセットの書き出し先;
