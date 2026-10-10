//! 生成台帳: 大規模世界の生成が、チャンクごとの増分の鍵とソースの内容のハッシュを覚えておく機械が読む台帳。
//! 鍵が一致するチャンクを焼き直さないために置く。保存場所は生成物の置き場の直下(パスの宣言の生成台帳)であり、カタログへは載せない。
//!
//! 台帳ファイルの読み書きは`生成台帳のファイル`が持ち、台帳そのものはパスもファイル操作も持たない。台帳をどこへ置くかはパスの宣言が決める。
//!
//! 増分の鍵は、チャンクごとに変わらない部分(乱数の種・生成器の版・生成器の実行ファイルの内容ハッシュ)を`heading`が、
//! チャンクごとに変わる部分(座標と内容ハッシュ)を`ledger`が持つ。畳み方は`content_hash`、本文の形式は`ledger_text`、
//! 増分が効いたかの数え上げは`rebake_tally`、材料が複数あるときの畳み方は`dependency_digest`にある。
//! 参照: `_doc/計画/ユビキタス言語.md`、`_doc/設計/大規模世界の生成と遠景.md`

#[cfg(test)]
mod cleanup_tests;
mod content_hash;
mod dependency_digest;
#[cfg(test)]
mod dependency_digest_tests;
mod error;
#[cfg(test)]
mod generation_ledger_tests;
mod generator_version;
mod heading;
mod ledger;
mod ledger_text;
#[cfg(test)]
mod ledger_text_tests;
mod map_seed;
mod read_result;
mod rebake_tally;
#[path = "generation_ledger/生成台帳のファイルの定義.rs"]
mod 生成台帳のファイルの定義;

pub use content_hash::内容ハッシュ;
pub use dependency_digest::try_calc今回の宣言と依存の内容ハッシュ;
pub use error::生成台帳の読み書きError;
pub use heading::生成台帳の見出し;
pub use ledger::{チャンクの焼き直し判定, 生成台帳};
pub use map_seed::{マップ生成の乱数の種, 種の由来};
pub use read_result::生成台帳の読み込み結果;
pub use rebake_tally::焼き直しの勘定;
pub use 生成台帳のファイルの定義::生成台帳のファイル;
