//! @explain @contract @coupled @see 置いた人物の名簿(ベイクした1つの世界に置く人物の一覧)と台本(進行の定義と人物ごとの会話の場面のList)の、ゲームの側が読む実行時の形。
//! 人物定義を扱う編集側のクレート(blitz_person_editing_core)を知らず、ベイク時に書き出されたバイト列を、カタログの安定IDだけを手がかりに受け取る。
//! 名簿と台本は同じベイクの組(`人物の名簿と台本`)としてカタログから一緒に読む。台本の場面の判定と会話の選び方は blitz_rpg_conversation の規則を使う。
//! 参照: `_doc/設計/人物定義の形式とベイクの実装の設計.md`「実行時の形の型(任務2との境目の契約)」

#![forbid(unsafe_code)]

#[cfg(test)]
#[path = "テストツール.rs"]
mod テストツール;

#[path = "チャンクの北西の角から測った単精度の位置def.rs"]
mod チャンクの北西の角から測った単精度の位置def;
#[path = "チャンクの北西の角から測った単精度の位置の生成error.rs"]
mod チャンクの北西の角から測った単精度の位置の生成error;
#[path = "人物の台本def.rs"]
mod 人物の台本def;
#[path = "人物の名前def.rs"]
mod 人物の名前def;
#[path = "人物の名前の生成error.rs"]
mod 人物の名前の生成error;
#[path = "人物の名簿と台本def.rs"]
mod 人物の名簿と台本def;
#[path = "人物の名簿と台本のread_error.rs"]
mod 人物の名簿と台本のread_error;
#[path = "人物の名簿と台本のカタログからの読み込み.rs"]
mod 人物の名簿と台本のカタログからの読み込み;
#[path = "人物の名簿と台本のカタログに載せるバイト列.rs"]
mod 人物の名簿と台本のカタログに載せるバイト列;
#[path = "人物の名簿と台本の生成error.rs"]
mod 人物の名簿と台本の生成error;
#[path = "人物の識別子def.rs"]
mod 人物の識別子def;
#[path = "人物の識別子の生成error.rs"]
mod 人物の識別子の生成error;
#[path = "人物を置いた位置def.rs"]
mod 人物を置いた位置def;
#[path = "内容の書き手def.rs"]
mod 内容の書き手def;
#[path = "内容の読み手def.rs"]
mod 内容の読み手def;
#[path = "台本def.rs"]
mod 台本def;
#[path = "台本のread_error.rs"]
mod 台本のread_error;
#[path = "台本のカタログでの安定id.rs"]
mod 台本のカタログでの安定id;
#[path = "台本の内容の書き手def.rs"]
mod 台本の内容の書き手def;
#[path = "台本の内容の読み手def.rs"]
mod 台本の内容の読み手def;
#[path = "台本の台詞の行def.rs"]
mod 台本の台詞の行def;
#[path = "台本の場面def.rs"]
mod 台本の場面def;
#[path = "台本の実行時のバイト列.rs"]
mod 台本の実行時のバイト列;
#[path = "台本の生成error.rs"]
mod 台本の生成error;
#[path = "台本の話者def.rs"]
mod 台本の話者def;
#[path = "名簿の内容の書き手def.rs"]
mod 名簿の内容の書き手def;
#[path = "名簿の内容の読み手def.rs"]
mod 名簿の内容の読み手def;
#[path = "番号付きの台本の場面def.rs"]
mod 番号付きの台本の場面def;
#[path = "置いた人物def.rs"]
mod 置いた人物def;
#[path = "置いた人物の名簿def.rs"]
mod 置いた人物の名簿def;
#[path = "置いた人物の名簿のread_error.rs"]
mod 置いた人物の名簿のread_error;
#[path = "置いた人物の名簿のカタログでの安定id.rs"]
mod 置いた人物の名簿のカタログでの安定id;
#[path = "置いた人物の名簿の実行時のバイト列.rs"]
mod 置いた人物の名簿の実行時のバイト列;
#[path = "置いた人物の名簿の生成error.rs"]
mod 置いた人物の名簿の生成error;

pub use チャンクの北西の角から測った単精度の位置def::チャンクの北西の角から測った単精度の位置;
pub use チャンクの北西の角から測った単精度の位置の生成error::チャンクの北西の角から測った単精度の位置の生成Error;
pub use 人物の台本def::人物の台本;
pub use 人物の名前def::人物の名前;
pub use 人物の名前の生成error::人物の名前の生成Error;
pub use 人物の名簿と台本def::人物の名簿と台本;
pub use 人物の名簿と台本のread_error::人物の名簿と台本のreadError;
pub use 人物の名簿と台本の生成error::人物の名簿と台本の生成Error;
pub use 人物の識別子def::人物の識別子;
pub use 人物の識別子の生成error::人物の識別子の生成Error;
pub use 人物を置いた位置def::人物を置いた位置;
pub use 台本def::台本;
pub use 台本のread_error::台本のreadError;
pub use 台本のカタログでの安定id::台本の安定IDの文字列;
pub use 台本の台詞の行def::台本の台詞の行;
pub use 台本の場面def::台本の場面;
pub use 台本の生成error::台本の生成Error;
pub use 台本の話者def::台本の話者;
pub use 番号付きの台本の場面def::番号付きの台本の場面;
pub use 置いた人物def::置いた人物;
pub use 置いた人物の名簿def::置いた人物の名簿;
pub use 置いた人物の名簿のread_error::置いた人物の名簿のreadError;
pub use 置いた人物の名簿のカタログでの安定id::置いた人物の名簿の安定IDの文字列;
pub use 置いた人物の名簿の生成error::置いた人物の名簿の生成Error;
