//! @coupled @purpose 完成した生成引数: 生成の指定から組み立て済みで、生成器がそのまま受け取れる語の並び。
//!
//! この型を通さないとセッションを始められない形にするのは、組み立てをセッションの中で行うと、失敗したときに未終了の
//! セッションが破棄されて閉じ忘れのpanicが起き、約束した型付きエラーが呼び出し元へ返らないためである。
//! 選択肢の文字列をここが私有するのは、同じ文字列が生成器側(`crates/blitz_asset_compiler/examples/ソースアセットの生成/生成の引数.rs`)
//! にもあり、食い違えば生成器が「知らない引数である」で失敗するためである。
//!
//! 注意: **ここが役割の型を生の語へ戻す唯一の境界である。** プロセスの引数は文字列でしか渡せない。指定の側は最後まで
//! 役割の型で運び、写しはこの器の中へ閉じる。値ごとの文字列は`spelling`が、積み方と値の検査は`語list`が持つ。

#[path = "arguments/bake.rs"]
mod bake;
#[path = "arguments/spelling.rs"]
mod spelling;
#[path = "arguments/ソースアセット.rs"]
mod ソースアセット;
#[path = "arguments/語list.rs"]
mod 語list;

use std::ffi::OsString;
use std::process::Command;

use super::error::生成器の起動Error;
use super::specification::生成の指定;
use bake::{try_焼く引数を足す, 焼く材料};
use ソースアセット::ソース生成の引数を足す;
use 語list::語List;

/// @contract 注意: 値として渡す語が選択肢の文字列に見えないことがこの型の不変条件である。
/// 構築の口は`try_from指定`だけであり、そこが検証を通す。
#[repr(transparent)]
pub(super) struct 完成した生成引数(Vec<OsString>);

impl 完成した生成引数 {
    pub(super) fn try_from指定(指定: &生成の指定<'_>) -> Result<Self, 生成器の起動Error> {
        let mut 並び = 語List::default();
        match 指定 {
            生成の指定::実行時形式を焼く {
                ソースルート,
                出力ルート,
                世界,
                同居植生個体数,
                テクスチャ格納の方式,
            } => try_焼く引数を足す(
                &mut 並び,
                焼く材料 {
                    ソースルート,
                    出力ルート,
                    世界: *世界,
                    同居植生個体数: *同居植生個体数,
                    テクスチャ格納の方式: *テクスチャ格納の方式,
                },
            )?,
            生成の指定::ソースアセットを生成する { ソースルート } => {
                ソース生成の引数を足す(&mut 並び, *ソースルート);
            }
            生成の指定::アセットの変更を見張る { ソースルート, 出力ルート } => {
                並び.パスを足す(ソースルート.プロセスの引数へ渡すディレクトリ());
                並び.パスを足す(出力ルート.プロセスの引数へ渡すディレクトリ());
            }
        }
        Ok(Self(並び.取り出す()))
    }

    pub(super) fn コマンドへ並べる(&self, コマンド: &mut Command) {
        コマンド.args(&self.0);
    }
}
