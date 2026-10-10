//! 生成台帳: 大規模世界の生成が、チャンクごとの増分の鍵とソースの内容のハッシュを覚えておく機械が読む台帳。
//! 鍵が一致するチャンクを焼き直さないために置く。保存場所は生成物の置き場の直下(パスの宣言の生成台帳)であり、カタログへは載せない。
//!
//! 台帳ファイルの読み書きは`生成台帳のファイル`が持ち、台帳そのものはパスもファイル操作も持たない。台帳をどこへ置くかはパスの宣言が決める。
//!
//! 増分の鍵は、チャンクごとに変わらない部分(乱数の種・生成器の版・生成器の実行ファイルの内容ハッシュ)を`heading`が、
//! チャンクごとに変わる部分(座標と内容ハッシュ)を`ledger`が持つ。畳み方は`content_hash`、本文の形式は`ledger_text`、
//! 増分が効いたかの数え上げは`rebake_tally`、材料が複数あるときの畳み方は`dependency_digest`にある。
//! 参照: `_doc/計画/ユビキタス言語.md`、`_doc/設計/大規模世界の生成と遠景.md`

#[path = "生成台帳def/error.rs"]
mod error;
#[path = "生成台帳def/heading.rs"]
mod heading;
#[path = "生成台帳def/ledger.rs"]
mod ledger;
#[path = "生成台帳def/マップ生成の乱数の種def.rs"]
mod マップ生成の乱数の種def;
#[path = "生成台帳def/依存の内容ハッシュ.rs"]
mod 依存の内容ハッシュ;
#[cfg(test)]
#[path = "生成台帳def/依存の内容ハッシュtests.rs"]
mod 依存の内容ハッシュtests;
#[path = "生成台帳def/内容ハッシュdef.rs"]
mod 内容ハッシュdef;
#[cfg(test)]
#[path = "生成台帳def/後始末tests.rs"]
mod 後始末tests;
#[path = "生成台帳def/焼き直しの勘定def.rs"]
mod 焼き直しの勘定def;
#[cfg(test)]
#[path = "生成台帳def/生成台帳tests.rs"]
mod 生成台帳tests;
#[path = "生成台帳def/生成台帳のファイルdef.rs"]
mod 生成台帳のファイルdef;
#[path = "生成台帳def/生成台帳の本文def.rs"]
mod 生成台帳の本文def;
#[cfg(test)]
#[path = "生成台帳def/生成台帳の本文tests.rs"]
mod 生成台帳の本文tests;
#[path = "生成台帳def/生成台帳の読み込み結果def.rs"]
mod 生成台帳の読み込み結果def;
#[path = "生成台帳def/生成器の版def.rs"]
mod 生成器の版def;

pub use error::生成台帳の読み書きError;
pub use heading::生成台帳の見出し;
pub use ledger::{チャンクの焼き直し判定, 生成台帳};
pub use マップ生成の乱数の種def::{マップ生成の乱数の種, 種の由来};
pub use 依存の内容ハッシュ::try_calc今回の宣言と依存の内容ハッシュ;
pub use 内容ハッシュdef::内容ハッシュ;
pub use 焼き直しの勘定def::焼き直しの勘定;
pub use 生成台帳のファイルdef::生成台帳のファイル;
pub use 生成台帳の読み込み結果def::生成台帳の読み込み結果;
