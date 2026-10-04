//! ビルドスクリプトで使う型と、埋め込みシェーダーの対応表をコンパイル対象へ展開するモジュール。

mod slangc_entry_compile;
mod slangc_locate;
#[path = "コンパイル対象.rs"]
mod コンパイル対象;
#[path = "コンパイル結果のファイル名.rs"]
mod コンパイル結果のファイル名;
#[path = "シェーダーのソースファイル名.rs"]
mod シェーダーのソースファイル名;
#[path = "シェーダーの入力ファイル.rs"]
mod シェーダーの入力ファイル;
#[path = "シェーダーの出力ファイル.rs"]
mod シェーダーの出力ファイル;
#[path = "シェーダーの置き場.rs"]
pub(crate) mod シェーダーの置き場;
#[path = "シェーダービルドエラー.rs"]
pub(crate) mod シェーダービルドエラー;
#[path = "シェーダー段.rs"]
mod シェーダー段;
#[path = "ビルドの出力先.rs"]
pub(crate) mod ビルドの出力先;
#[path = "埋め込みシェーダーの対応表の展開.rs"]
mod 埋め込みシェーダーの対応表の展開;

pub(crate) use slangc_entry_compile::シェーダーのコンパイル;
pub(crate) use slangc_locate::スラングコンパイラの所在;
