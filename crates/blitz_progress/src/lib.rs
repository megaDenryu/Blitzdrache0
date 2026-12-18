//! @proof @explain @contract @purpose @rejected @coupled @see 進行の定義の語彙と規則。進行とは、物語の章と1日の時間帯の組のことであり、進行の定義とは、章の名前の一覧と時間帯の名前の一覧のことである。
//!
//! このクレートは、名前から番号を特定する関数(`進行の定義::find章の番号` など)と、番号で表した進行の条件(`進行の条件`)が、今の進行(`進行の時点`)に合うかの判定を持つ。
//! 章と時間帯の全部の組は、`進行の定義::iter時点` が、章の順・その中で時間帯の順に、名前と一緒に並べる(`名前のある時点`)。
//! 時点を動かす命令は、章の動き(`章の動きCommand`)と時間帯の動き(`時間帯の動きCommand`)とその組(`進行の動きCommands`)であり、`進行の定義::calc動かした時点` が、章は端で止まり時間帯は1日を回る決まりで、動かした時点を返す。
//! 名前は文字どおりに比べる。前後の空白・全角と半角・Unicode の正規化を揃えない。揃えると、人と AI が書いた名前と、画面とコマンドに出る名前が別の文字列になるためである。
//! 章も時間帯も、一覧の中で名前が重ならない。名前から番号を1つに決められなくなるためである。
//!
//! 注意: このクレートは serde・エディターの核・エンジン・会話に、推移的にも依存しない。本番のゲームとエディターの両方が使うためである。直接の依存の向きは `xtask/src/conform/依存の白リスト/ledger.rs` の白リストが機械で強制する。
//! 参照: `_doc/設計/進行の定義の実装の設計.md` の判断1・2・3。

#![forbid(unsafe_code)]

#[path = "名前のある時点def.rs"]
mod 名前のある時点def;
#[path = "名前の重なりdef.rs"]
mod 名前の重なりdef;
#[path = "時間帯の動きcommand.rs"]
mod 時間帯の動きcommand;
#[path = "時間帯の名前def.rs"]
mod 時間帯の名前def;
#[path = "時間帯の指定def.rs"]
mod 時間帯の指定def;
#[path = "時間帯の番号def.rs"]
mod 時間帯の番号def;
#[path = "空でない文字列def.rs"]
mod 空でない文字列def;
#[path = "章の動きcommand.rs"]
mod 章の動きcommand;
#[path = "章の名前def.rs"]
mod 章の名前def;
#[path = "章の番号def.rs"]
mod 章の番号def;
#[path = "章の番号の範囲def.rs"]
mod 章の番号の範囲def;
#[path = "章の番号の範囲の生成error.rs"]
mod 章の番号の範囲の生成error;
#[path = "進行の動きcommands.rs"]
mod 進行の動きcommands;
#[path = "進行の名前の生成error.rs"]
mod 進行の名前の生成error;
#[path = "進行の定義def.rs"]
mod 進行の定義def;
#[path = "進行の定義の生成error.rs"]
mod 進行の定義の生成error;
#[path = "進行の時点def.rs"]
mod 進行の時点def;
#[path = "進行の時点の特定error.rs"]
mod 進行の時点の特定error;
#[path = "進行の条件def.rs"]
mod 進行の条件def;

pub use 名前のある時点def::名前のある時点;
pub use 名前の重なりdef::名前の重なり;
pub use 時間帯の動きcommand::時間帯の動きCommand;
pub use 時間帯の名前def::時間帯の名前;
pub use 時間帯の指定def::時間帯の指定;
pub use 時間帯の番号def::時間帯の番号;
pub use 章の動きcommand::章の動きCommand;
pub use 章の名前def::章の名前;
pub use 章の番号def::章の番号;
pub use 章の番号の範囲def::章の番号の範囲;
pub use 章の番号の範囲の生成error::章の番号の範囲の生成Error;
pub use 進行の動きcommands::進行の動きCommands;
pub use 進行の名前の生成error::進行の名前の生成Error;
pub use 進行の定義def::進行の定義;
pub use 進行の定義の生成error::進行の定義の生成Error;
pub use 進行の時点def::進行の時点;
pub use 進行の時点の特定error::進行の時点の特定Error;
pub use 進行の条件def::進行の条件;

use 空でない文字列def::空でない文字列;
