//! @explain @purpose 1つの世界のソースを、カタログ・チャンク目録・生成台帳を含む実行時形式へ焼く処理。
//! CLIとエディターが同じ増分コンパイルを直接呼べるよう、処理本体をライブラリ側に置く。

#[path = "実行時形式へのコンパイル/archetype_identity.rs"]
mod archetype_identity;
#[path = "実行時形式へのコンパイル/compilation.rs"]
mod compilation;
#[path = "実行時形式へのコンパイル/error.rs"]
mod error;
#[path = "実行時形式へのコンパイル/world.rs"]
mod world;
#[path = "実行時形式へのコンパイル/エディターチャンクのソースディレクトリkind.rs"]
mod エディターチャンクのソースディレクトリkind;
#[path = "実行時形式へのコンパイル/コンパイル対象.rs"]
mod コンパイル対象;
#[path = "実行時形式へのコンパイル/ソースの形式.rs"]
mod ソースの形式;
#[path = "実行時形式へのコンパイル/チャンクの中身の安定id.rs"]
mod チャンクの中身の安定id;
#[path = "実行時形式へのコンパイル/ベイクするチャンクの中身map.rs"]
mod ベイクするチャンクの中身map;
#[path = "実行時形式へのコンパイル/ベイクするプレハブlist.rs"]
mod ベイクするプレハブlist;
#[path = "実行時形式へのコンパイル/ベイクする声の素材def.rs"]
mod ベイクする声の素材def;
#[path = "実行時形式へのコンパイル/世界に1つ置くアセット.rs"]
mod 世界に1つ置くアセット;
#[path = "実行時形式へのコンパイル/個体数の勘定def.rs"]
mod 個体数の勘定def;
#[path = "実行時形式へのコンパイル/出力ルートへの書き込みの有無def.rs"]
mod 出力ルートへの書き込みの有無def;
#[path = "実行時形式へのコンパイル/前回のベイクdef.rs"]
mod 前回のベイクdef;
#[path = "実行時形式へのコンパイル/台帳への記録kind.rs"]
mod 台帳への記録kind;
#[path = "実行時形式へのコンパイル/声の素材のベイク.rs"]
mod 声の素材のベイク;
#[path = "実行時形式へのコンパイル/実行時形式の書き出し係def.rs"]
mod 実行時形式の書き出し係def;
#[path = "実行時形式へのコンパイル/宣言を取り込む係def.rs"]
mod 宣言を取り込む係def;
#[path = "実行時形式へのコンパイル/対象1件の書き出し係def.rs"]
mod 対象1件の書き出し係def;
#[path = "実行時形式へのコンパイル/植生定義の正本def.rs"]
mod 植生定義の正本def;
#[path = "実行時形式へのコンパイル/焼き上がりの報告.rs"]
mod 焼き上がりの報告;
#[path = "実行時形式へのコンパイル/焼く世界の指定def.rs"]
mod 焼く世界の指定def;
#[path = "実行時形式へのコンパイル/生成台帳を見て焼く.rs"]
mod 生成台帳を見て焼く;
#[path = "実行時形式へのコンパイル/登録する声def.rs"]
mod 登録する声def;
#[path = "実行時形式へのコンパイル/置いた個体の勘定def.rs"]
mod 置いた個体の勘定def;

pub use compilation::実行時アセットのコンパイル;
pub use error::実行時アセットのコンパイルError;
pub use world::{try_キツネの寸法の一様倍率, 対象世界};
pub use ベイクする声の素材def::ベイクする声の素材;
pub use 植生定義の正本def::植生定義ID;
pub(crate) use 植生定義の正本def::{全植生定義, 識別子から植生定義を参照する};
pub use 焼く世界の指定def::{焼く世界の指定, 焼く世界の指定組み立て器};
