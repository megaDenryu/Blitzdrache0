//! @explain @see ソースアセットの書き出し。担当するのは、保管庫が持つ大域世界とチャンクを
//! blitz_asset_compilerのソースアセット形式(高さ場+チャンク目録)へ変換して`assets/<世界名>/`へ
//! 書き出すことである。参照: `_doc/設計/ゲーム開発用エディター基盤.md`「判断5」

#[path = "export/command.rs"]
mod command;
#[path = "export/destination.rs"]
mod destination;
#[path = "export/error.rs"]
mod error;
#[path = "export/response.rs"]
mod response;
#[path = "export/result.rs"]
mod result;
#[path = "export/エディターチャンクのソース.rs"]
mod エディターチャンクのソース;
#[path = "export/チャンクのアセットのファイル名.rs"]
mod チャンクのアセットのファイル名;
#[path = "export/チャンク目録の本文.rs"]
mod チャンク目録の本文;
#[path = "export/出力世界名def.rs"]
mod 出力世界名def;
#[path = "export/建物一棟.rs"]
mod 建物一棟;
#[path = "export/数値の変換.rs"]
mod 数値の変換;

pub use command::ソースアセット書き出しコマンド;
pub use destination::世界ソース出力先;
pub use error::書き出しError;
pub use result::書き出し結果;
pub use 出力世界名def::出力世界名;
pub use 建物一棟::一棟だけの検証世界を書き出すコマンド;
