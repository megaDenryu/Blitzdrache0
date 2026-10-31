//! PE(Portable Executable。Windows の実行ファイルと DLL の形式)の公開表と取り込みの表の読み取り。
//! 受け取るのはファイルのバイト列、返すのは公開表の名前の数と公開のアドレスの数、通常の取り込みの表と遅延の取り込みの表に出る DLL の名前の並びである。
//!
//! std だけで読む。範囲の外を指す値・途中で切れた表・対応しない形(32ビットなど)は、合格にせず型付きエラーで返す。
//! 本番の漏れの検査が実行ファイルの取り込みの表を確かめるのに使い、開発中のビルドを組むコマンドが公開名の数を数えるのに使う。
//! 読むのは表の数と名前だけであり、実行ファイルの意味(関数の中身・再配置・署名)は読まない。
//! 参照: `_doc/設計/試遊のDLLの実装の設計.md` の3.4と3.5

#[path = "peの表の読み取り/dllの名前def.rs"]
mod dllの名前def;
#[path = "peの表の読み取り/dllの名前の生成errordef.rs"]
mod dllの名前の生成errordef;
#[path = "peの表の読み取り/peのイメージdef.rs"]
mod peのイメージdef;
#[path = "peの表の読み取り/peの表def.rs"]
mod peの表def;
#[path = "peの表の読み取り/peの表のparseerrordef.rs"]
mod peの表のparseerrordef;
#[path = "peの表の読み取り/バイト列の読み手def.rs"]
mod バイト列の読み手def;
#[path = "peの表の読み取り/ファイル上の位置def.rs"]
mod ファイル上の位置def;
#[path = "peの表の読み取り/公開表の要約def.rs"]
mod 公開表の要約def;
#[path = "peの表の読み取り/区画の表def.rs"]
mod 区画の表def;
#[path = "peの表の読み取り/取り込みの表def.rs"]
mod 取り込みの表def;
#[path = "peの表の読み取り/相対仮想アドレスdef.rs"]
mod 相対仮想アドレスdef;

pub(crate) use dllの名前def::DLLの名前;
pub(crate) use peの表def::PEの表;
pub use peの表のparseerrordef::PEの表のparseError;
pub use 公開表の要約def::公開表の要約;
pub use 取り込みの表def::PEの取り込みの表;
