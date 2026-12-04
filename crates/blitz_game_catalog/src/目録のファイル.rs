//! 目録のファイル: 目録のファイルのパスの宣言と、目録のファイルの形式のバージョン(リリースバージョンと開発バージョンの組。このクレートの定数)と、読めなかった理由(形式のバージョンが合わない・壊れている)の型(契約B5)。
//! 目録を JSON の文字列へ書く関数と、文字列を読んで目録にする関数は、`目録の形` の `目録` が持つ。ファイルを開く・書く処理や、ファイルが存在しない場合の判別は呼び出し側が行う。
//! 参照: `_doc/設計/パーツとゲームの物の木の実装/任務Bの作戦と境目の契約.md` の契約B5、`.claude/規約/保存の形のバージョン.md`。

#[path = "目録のファイル/目録のファイルのjsonのparseerrordef.rs"]
mod 目録のファイルのjsonのparseerrordef;
#[path = "目録のファイル/目録のファイルのparseerrordef.rs"]
mod 目録のファイルのparseerrordef;
#[path = "目録のファイル/目録のファイルのパスの宣言.rs"]
mod 目録のファイルのパスの宣言;
#[path = "目録のファイル/目録のファイルの内容破損errordef.rs"]
mod 目録のファイルの内容破損errordef;
#[path = "目録のファイル/目録の形式のバージョンdef.rs"]
mod 目録の形式のバージョンdef;

pub use 目録のファイルのjsonのparseerrordef::目録のファイルのJSONのparseError;
pub use 目録のファイルのparseerrordef::目録のファイルのparseError;
pub use 目録のファイルのパスの宣言::目録のファイルのパス;
pub use 目録のファイルの内容破損errordef::目録のファイルの内容破損Error;
pub use 目録の形式のバージョンdef::目録の形式のバージョン;
